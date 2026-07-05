#![no_std]
#![deny(unsafe_code)]

#[cfg(test)]
extern crate std;

pub mod flight;
pub mod ports;
pub mod telemetry;
pub mod units;

pub use flight::{
    DeploymentStatus, FlightComputer, FlightConfig, FlightDecision, FlightPhase, SensorSample,
};
pub use telemetry::{decode_frame, encode_frame, GpsFix, TelemetryFrame};
pub use units::{Centimeters, CentimetersPerSecond, MilliG, Milliseconds, Millivolts};
