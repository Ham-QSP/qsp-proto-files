//! Encodes/decodes the golden messages shared with the TypeScript package tests
//! (`testdata/agent_control_messages.txt`) to guarantee wire compatibility.

use std::collections::BTreeMap;

use prost::Message;
use qsp_proto_files::qsp::message::v1::{
    agent_control_message, agent_message, transceiver_message, AgentControlMessage, AgentMessage,
    AgentStatusMessage, AgentSubsystem, Band, HelloCommand, RigAntenna, RigBandMessage,
    RigCapabilitiesMessage, RigFilterMessage, RigFrequencyMessage, RigFrequencyRangeMessage,
    RigFunction, RigFunctionCapability, RigFunctionMessage, RigLevel, RigLevelCapability,
    RigLevelMessage, RigModeFilters, RigModeMessage, RigRitCapability, RigRitMessage,
    RigTransmitAction, RigTransmitCapability, RigTransmitCommandMessage, RigTransmitEnd,
    RigTransmitState, RigTransmitStateMessage, RigVfoFlag, RigVfoMode, RigVfoOperation,
    RigVfoOperationMessage, SubsystemState, SubsystemStatus, SubsystemStep, TransceiverMessage,
};

const FIXTURES: &str = include_str!("../../../testdata/agent_control_messages.txt");

fn fixtures() -> BTreeMap<&'static str, Vec<u8>> {
    FIXTURES
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let mut parts = line.split_whitespace();
            let name = parts.next().unwrap();
            (name, decode_hex(parts.next().unwrap_or("")))
        })
        .collect()
}

fn decode_hex(hex: &str) -> Vec<u8> {
    assert!(hex.len() % 2 == 0, "odd hex length: {hex}");
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect()
}

fn transceiver(message: transceiver_message::TransceiverMessage) -> AgentControlMessage {
    AgentControlMessage {
        message: Some(agent_control_message::Message::Transceiver(
            TransceiverMessage {
                transceiver_message: Some(message),
            },
        )),
    }
}

fn messages() -> BTreeMap<&'static str, AgentControlMessage> {
    use transceiver_message::TransceiverMessage as Rig;

    BTreeMap::from([
        (
            "hello",
            AgentControlMessage {
                message: Some(agent_control_message::Message::Agent(AgentMessage {
                    agent_message: Some(agent_message::AgentMessage::Hello(HelloCommand {
                        protocol_version_major: 1,
                        protocol_version_minor: 2,
                    })),
                })),
            },
        ),
        (
            "status",
            AgentControlMessage {
                message: Some(agent_control_message::Message::Agent(AgentMessage {
                    agent_message: Some(agent_message::AgentMessage::Status(AgentStatusMessage {
                        subsystems: vec![
                            SubsystemStatus {
                                subsystem: AgentSubsystem::Transceiver.into(),
                                state: SubsystemState::Initialization.into(),
                                step: SubsystemStep::TransceiverConnecting.into(),
                                error_message: String::new(),
                            },
                            SubsystemStatus {
                                subsystem: AgentSubsystem::Audio.into(),
                                state: SubsystemState::Error.into(),
                                step: SubsystemStep::Unspecified.into(),
                                error_message: "no audio input device".into(),
                            },
                        ],
                    })),
                })),
            },
        ),
        (
            "frequency",
            transceiver(Rig::FrequencyMessage(RigFrequencyMessage {
                vfo_id: 1,
                frequency: 14_074_000,
            })),
        ),
        (
            "mode",
            transceiver(Rig::ModeMessage(RigModeMessage {
                vfo_id: 1,
                mode: RigVfoMode::Usb.into(),
            })),
        ),
        (
            "band",
            transceiver(Rig::BandMessage(RigBandMessage {
                vfo_id: 2,
                band: Band::Band20m.into(),
            })),
        ),
        (
            "vfo_operation",
            transceiver(Rig::RigVfoMessage(RigVfoOperationMessage {
                vfo_id: 1,
                operation: RigVfoOperation::BandDown.into(),
            })),
        ),
        (
            "capabilities",
            transceiver(Rig::RigCapabilitiesMessage(RigCapabilitiesMessage {
                rig_model: 3073,
                model_name: "IC-7300".into(),
                manufacturer_name: "Icom".into(),
                rx_frequency_ranges: vec![RigFrequencyRangeMessage {
                    list_id: 1,
                    lower_frequency_hz: 30_000,
                    upper_frequency_hz: 74_800_000,
                    modes: vec![
                        RigVfoMode::Am.into(),
                        RigVfoMode::Cw.into(),
                        RigVfoMode::Usb.into(),
                        RigVfoMode::Lsb.into(),
                    ],
                    vfo: vec![RigVfoFlag::A.into(), RigVfoFlag::B.into()],
                    antenna: vec![RigAntenna::RigAntenna1.into()],
                    label: Some("HF/6m".into()),
                }],
                tx_frequency_ranges: vec![RigFrequencyRangeMessage {
                    list_id: 2,
                    lower_frequency_hz: 1_800_000,
                    upper_frequency_hz: 10_000_000_000,
                    modes: vec![RigVfoMode::Fm.into()],
                    vfo: vec![RigVfoFlag::Curr.into()],
                    antenna: vec![],
                    label: None,
                }],
                ..Default::default()
            })),
        ),
        (
            "level",
            transceiver(Rig::LevelMessage(RigLevelMessage {
                vfo_id: 1,
                level: RigLevel::Squelch.into(),
                value: 0.5,
            })),
        ),
        (
            "function",
            transceiver(Rig::FunctionMessage(RigFunctionMessage {
                vfo_id: 1,
                function: RigFunction::NoiseReduction.into(),
                enabled: true,
            })),
        ),
        (
            "filter",
            transceiver(Rig::FilterMessage(RigFilterMessage {
                vfo_id: 1,
                width_hz: 2400,
            })),
        ),
        (
            "capabilities_controls",
            transceiver(Rig::RigCapabilitiesMessage(RigCapabilitiesMessage {
                rig_model: 1,
                levels: vec![
                    RigLevelCapability {
                        level: RigLevel::Squelch.into(),
                        readable: true,
                        settable: true,
                        min: 0.0,
                        max: 1.0,
                        step: 0.25,
                    },
                    RigLevelCapability {
                        level: RigLevel::Preamp.into(),
                        readable: true,
                        settable: false,
                        min: 0.0,
                        max: 20.0,
                        step: 0.0,
                    },
                ],
                functions: vec![RigFunctionCapability {
                    function: RigFunction::NoiseBlanker.into(),
                    readable: true,
                    settable: true,
                }],
                preamp_db: vec![10, 20],
                filters: vec![RigModeFilters {
                    mode: RigVfoMode::Usb.into(),
                    normal_width_hz: 2400,
                    widths_hz: vec![1800, 2400, 3000],
                }],
                ..Default::default()
            })),
        ),
        (
            "rit",
            transceiver(Rig::RitMessage(RigRitMessage {
                vfo_id: 1,
                enabled: true,
                offset_hz: -500,
            })),
        ),
        (
            "capabilities_rx",
            transceiver(Rig::RigCapabilitiesMessage(RigCapabilitiesMessage {
                levels: vec![
                    RigLevelCapability {
                        level: RigLevel::Attenuator.into(),
                        readable: true,
                        settable: true,
                        min: 0.0,
                        max: 30.0,
                        step: 0.0,
                    },
                    RigLevelCapability {
                        level: RigLevel::RfGain.into(),
                        readable: true,
                        settable: true,
                        min: 0.0,
                        max: 1.0,
                        step: 0.0,
                    },
                ],
                attenuator_db: vec![10, 20, 30],
                rit: Some(RigRitCapability {
                    max_offset_hz: 9990,
                    switchable: true,
                    readable: true,
                    settable: true,
                }),
                ..Default::default()
            })),
        ),
        (
            "transmit_command",
            transceiver(Rig::TransmitCommandMessage(RigTransmitCommandMessage {
                action: RigTransmitAction::Start.into(),
            })),
        ),
        (
            "transmit_state",
            transceiver(Rig::TransmitStateMessage(RigTransmitStateMessage {
                state: RigTransmitState::Transmit.into(),
                own: true,
                end: RigTransmitEnd::Unspecified.into(),
            })),
        ),
        (
            "capabilities_tx",
            transceiver(Rig::RigCapabilitiesMessage(RigCapabilitiesMessage {
                levels: vec![
                    RigLevelCapability {
                        level: RigLevel::RfPower.into(),
                        readable: true,
                        settable: true,
                        min: 0.05,
                        max: 1.0,
                        step: 0.0,
                    },
                    RigLevelCapability {
                        level: RigLevel::Compressor.into(),
                        readable: true,
                        settable: true,
                        min: 0.0,
                        max: 1.0,
                        step: 0.0,
                    },
                ],
                functions: vec![
                    RigFunctionCapability {
                        function: RigFunction::Compressor.into(),
                        readable: true,
                        settable: true,
                    },
                    RigFunctionCapability {
                        function: RigFunction::Tuner.into(),
                        readable: true,
                        settable: true,
                    },
                ],
                transmit: Some(RigTransmitCapability {
                    allowed: true,
                    time_limit_seconds: 180,
                    tune: true,
                }),
                ..Default::default()
            })),
        ),
        ("empty", AgentControlMessage::default()),
    ])
}

#[test]
fn fixtures_cover_every_message() {
    let fixture_names: Vec<_> = fixtures().into_keys().collect();
    let message_names: Vec<_> = messages().into_keys().collect();
    assert_eq!(fixture_names, message_names);
}

#[test]
fn messages_encode_to_golden_bytes() {
    let fixtures = fixtures();
    for (name, message) in messages() {
        assert_eq!(message.encode_to_vec(), fixtures[name], "{name}");
    }
}

#[test]
fn golden_bytes_decode_to_messages() {
    let fixtures = fixtures();
    for (name, message) in messages() {
        let decoded = AgentControlMessage::decode(fixtures[name].as_slice()).unwrap();
        assert_eq!(decoded, message, "{name}");
    }
}
