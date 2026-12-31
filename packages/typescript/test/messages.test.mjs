// Encodes/decodes the golden messages shared with the Rust crate tests
// (testdata/agent_control_messages.txt) to guarantee wire compatibility.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { create, equals, fromBinary, toBinary } from "@bufbuild/protobuf";
import {
  AgentControlMessageSchema,
  AgentSubsystem,
  Band,
  SubsystemState,
  SubsystemStep,
  RigAntenna,
  RigFunction,
  RigLevel,
  RigTransmitAction,
  RigTransmitEnd,
  RigTransmitState,
  RigVfoFlag,
  RigVfoMode,
  RigVfoOperation,
} from "../dist/index.js";

const fixtureUrl = new URL("../../../testdata/agent_control_messages.txt", import.meta.url);

function loadFixtures() {
  const fixtures = new Map();
  for (const line of readFileSync(fixtureUrl, "utf8").split("\n")) {
    const trimmed = line.trim();
    if (trimmed === "" || trimmed.startsWith("#")) continue;
    const [name, hex = ""] = trimmed.split(/\s+/);
    fixtures.set(name, hex);
  }
  return fixtures;
}

const transceiver = (oneof) =>
  create(AgentControlMessageSchema, {
    message: { case: "transceiver", value: { transceiverMessage: oneof } },
  });

const messages = {
  hello: create(AgentControlMessageSchema, {
    message: {
      case: "agent",
      value: { agentMessage: { case: "hello", value: { protocolVersionMajor: 1, protocolVersionMinor: 2 } } },
    },
  }),
  status: create(AgentControlMessageSchema, {
    message: {
      case: "agent",
      value: {
        agentMessage: {
          case: "status",
          value: {
            subsystems: [
              {
                subsystem: AgentSubsystem.TRANSCEIVER,
                state: SubsystemState.INITIALIZATION,
                step: SubsystemStep.TRANSCEIVER_CONNECTING,
              },
              {
                subsystem: AgentSubsystem.AUDIO,
                state: SubsystemState.ERROR,
                errorMessage: "no audio input device",
              },
            ],
          },
        },
      },
    },
  }),
  frequency: transceiver({ case: "frequencyMessage", value: { vfoId: 1, frequency: 14_074_000n } }),
  mode: transceiver({ case: "modeMessage", value: { vfoId: 1, mode: RigVfoMode.USB } }),
  band: transceiver({ case: "bandMessage", value: { vfoId: 2, band: Band.BAND_20M } }),
  vfo_operation: transceiver({
    case: "rigVfoMessage",
    value: { vfoId: 1, operation: RigVfoOperation.BAND_DOWN },
  }),
  capabilities: transceiver({
    case: "rigCapabilitiesMessage",
    value: {
      rigModel: 3073,
      modelName: "IC-7300",
      manufacturerName: "Icom",
      rxFrequencyRanges: [
        {
          listId: 1,
          lowerFrequencyHz: 30_000n,
          upperFrequencyHz: 74_800_000n,
          modes: [RigVfoMode.AM, RigVfoMode.CW, RigVfoMode.USB, RigVfoMode.LSB],
          vfo: [RigVfoFlag.A, RigVfoFlag.B],
          antenna: [RigAntenna.RIG_ANTENNA_1],
          label: "HF/6m",
        },
      ],
      txFrequencyRanges: [
        {
          listId: 2,
          lowerFrequencyHz: 1_800_000n,
          upperFrequencyHz: 10_000_000_000n,
          modes: [RigVfoMode.FM],
          vfo: [RigVfoFlag.CURR],
          antenna: [],
        },
      ],
    },
  }),
  level: transceiver({
    case: "levelMessage",
    value: { vfoId: 1, level: RigLevel.SQUELCH, value: 0.5 },
  }),
  function: transceiver({
    case: "functionMessage",
    value: { vfoId: 1, function: RigFunction.NOISE_REDUCTION, enabled: true },
  }),
  filter: transceiver({ case: "filterMessage", value: { vfoId: 1, widthHz: 2400 } }),
  capabilities_controls: transceiver({
    case: "rigCapabilitiesMessage",
    value: {
      rigModel: 1,
      levels: [
        { level: RigLevel.SQUELCH, readable: true, settable: true, min: 0, max: 1, step: 0.25 },
        { level: RigLevel.PREAMP, readable: true, settable: false, min: 0, max: 20, step: 0 },
      ],
      functions: [{ function: RigFunction.NOISE_BLANKER, readable: true, settable: true }],
      preampDb: [10, 20],
      filters: [{ mode: RigVfoMode.USB, normalWidthHz: 2400, widthsHz: [1800, 2400, 3000] }],
    },
  }),
  rit: transceiver({
    case: "ritMessage",
    value: { vfoId: 1, enabled: true, offsetHz: -500 },
  }),
  capabilities_rx: transceiver({
    case: "rigCapabilitiesMessage",
    value: {
      levels: [
        { level: RigLevel.ATTENUATOR, readable: true, settable: true, min: 0, max: 30, step: 0 },
        { level: RigLevel.RF_GAIN, readable: true, settable: true, min: 0, max: 1, step: 0 },
      ],
      attenuatorDb: [10, 20, 30],
      rit: { maxOffsetHz: 9990, switchable: true, readable: true, settable: true },
    },
  }),
  transmit_command: transceiver({
    case: "transmitCommandMessage",
    value: { action: RigTransmitAction.START },
  }),
  transmit_state: transceiver({
    case: "transmitStateMessage",
    value: { state: RigTransmitState.TRANSMIT, own: true, end: RigTransmitEnd.UNSPECIFIED },
  }),
  capabilities_tx: transceiver({
    case: "rigCapabilitiesMessage",
    value: {
      levels: [
        // Rounded to a 32-bit float, as it is once decoded
        { level: RigLevel.RF_POWER, readable: true, settable: true, min: Math.fround(0.05), max: 1, step: 0 },
        { level: RigLevel.COMPRESSOR, readable: true, settable: true, min: 0, max: 1, step: 0 },
      ],
      functions: [
        { function: RigFunction.COMPRESSOR, readable: true, settable: true },
        { function: RigFunction.TUNER, readable: true, settable: true },
      ],
      transmit: { allowed: true, timeLimitSeconds: 180, tune: true },
    },
  }),
  empty: create(AgentControlMessageSchema),
};

const toHex = (bytes) => Buffer.from(bytes).toString("hex");

test("fixtures cover every message", () => {
  assert.deepEqual([...loadFixtures().keys()].sort(), Object.keys(messages).sort());
});

for (const [name, message] of Object.entries(messages)) {
  test(`${name}: encodes to the golden bytes`, () => {
    assert.equal(toHex(toBinary(AgentControlMessageSchema, message)), loadFixtures().get(name));
  });

  test(`${name}: decodes the golden bytes`, () => {
    const decoded = fromBinary(AgentControlMessageSchema, Buffer.from(loadFixtures().get(name), "hex"));
    assert.ok(equals(AgentControlMessageSchema, decoded, message));
  });
}
