use serde::{Deserialize, Serialize};

use crate::{
    flight::{DeploymentStatus, FlightPhase, SensorSample},
    units::{Centimeters, Milliseconds},
};

pub const TELEMETRY_MAX_PACKET_BYTES: usize = 128;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct GpsFix {
    pub latitude_e7: i32,
    pub longitude_e7: i32,
    pub altitude: Centimeters,
    pub time_utc_hhmmss: Option<u32>,
    pub satellites: Option<u8>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct TelemetryFrame {
    pub sequence: u32,
    pub time: Milliseconds,
    pub phase: FlightPhase,
    pub deployment: DeploymentStatus,
    pub baro_altitude: Option<Centimeters>,
    pub vertical_velocity_cm_s: Option<i32>,
    pub acceleration_mg: Option<i32>,
    pub gps: Option<GpsFix>,
    pub battery_mv: Option<u16>,
}

impl TelemetryFrame {
    pub const fn from_sample(
        sequence: u32,
        phase: FlightPhase,
        deployment: DeploymentStatus,
        sample: SensorSample,
    ) -> Self {
        Self {
            sequence,
            time: sample.time,
            phase,
            deployment,
            baro_altitude: sample.baro_altitude,
            vertical_velocity_cm_s: match sample.vertical_velocity {
                Some(velocity) => Some(velocity.0),
                None => None,
            },
            acceleration_mg: match sample.acceleration {
                Some(acceleration) => Some(acceleration.0),
                None => None,
            },
            gps: sample.gps,
            battery_mv: match sample.battery {
                Some(battery) => Some(battery.0),
                None => None,
            },
        }
    }
}

pub fn encode_frame<'a>(
    frame: &TelemetryFrame,
    buffer: &'a mut [u8],
) -> Result<&'a [u8], postcard::Error> {
    postcard::to_slice(frame, buffer).map(|encoded| &*encoded)
}

pub fn decode_frame(bytes: &[u8]) -> Result<TelemetryFrame, postcard::Error> {
    postcard::from_bytes(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        flight::{FlightPhase, SensorSample},
        units::{CentimetersPerSecond, MilliG, Millivolts},
    };

    #[test]
    fn telemetry_round_trips_with_postcard() {
        let sample = SensorSample {
            time: Milliseconds(42),
            baro_altitude: Some(Centimeters(1_234)),
            vertical_velocity: Some(CentimetersPerSecond(-50)),
            acceleration: Some(MilliG(980)),
            gps: Some(GpsFix {
                latitude_e7: -368_484_610,
                longitude_e7: 1_747_633_310,
                altitude: Centimeters(12_345),
                time_utc_hhmmss: Some(123_456),
                satellites: Some(8),
            }),
            battery: Some(Millivolts(7_400)),
        };
        let frame = TelemetryFrame::from_sample(
            7,
            FlightPhase::Coast,
            DeploymentStatus {
                drogue_commanded: true,
                main_commanded: false,
            },
            sample,
        );
        let mut buffer = [0; TELEMETRY_MAX_PACKET_BYTES];

        let encoded = encode_frame(&frame, &mut buffer).expect("telemetry should encode");
        let decoded = decode_frame(encoded).expect("telemetry should decode");

        assert_eq!(decoded, frame);
    }
}
