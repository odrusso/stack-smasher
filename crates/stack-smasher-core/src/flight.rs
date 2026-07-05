use serde::{Deserialize, Serialize};

use crate::{
    telemetry::{GpsFix, TelemetryFrame},
    units::{Centimeters, CentimetersPerSecond, MilliG, Milliseconds, Millivolts},
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[repr(u8)]
pub enum FlightPhase {
    #[default]
    Boot = 0,
    Armed = 1,
    Boost = 2,
    Coast = 3,
    DrogueDeployed = 4,
    MainDeployed = 5,
    Landed = 6,
    Fault = 7,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct DeploymentStatus {
    pub drogue_commanded: bool,
    pub main_commanded: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FlightConfig {
    pub liftoff_altitude: Centimeters,
    pub liftoff_velocity: CentimetersPerSecond,
    pub liftoff_acceleration: MilliG,
    pub apogee_min_time: Milliseconds,
    pub main_deploy_altitude: Centimeters,
    pub main_deploy_lockout: Milliseconds,
    pub landing_altitude: Centimeters,
    pub landing_velocity: CentimetersPerSecond,
    pub landing_hold_time: Milliseconds,
}

impl Default for FlightConfig {
    fn default() -> Self {
        Self {
            liftoff_altitude: Centimeters(500),
            liftoff_velocity: CentimetersPerSecond(1_000),
            liftoff_acceleration: MilliG(3_000),
            apogee_min_time: Milliseconds(1_500),
            main_deploy_altitude: Centimeters(15_000),
            main_deploy_lockout: Milliseconds(1_000),
            landing_altitude: Centimeters(300),
            landing_velocity: CentimetersPerSecond(150),
            landing_hold_time: Milliseconds(10_000),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct SensorSample {
    pub time: Milliseconds,
    pub baro_altitude: Option<Centimeters>,
    pub vertical_velocity: Option<CentimetersPerSecond>,
    pub acceleration: Option<MilliG>,
    pub gps: Option<GpsFix>,
    pub battery: Option<Millivolts>,
}

impl SensorSample {
    pub const fn new(time: Milliseconds) -> Self {
        Self {
            time,
            baro_altitude: None,
            vertical_velocity: None,
            acceleration: None,
            gps: None,
            battery: None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FlightDecision {
    pub fire_drogue: bool,
    pub fire_main: bool,
    pub telemetry: TelemetryFrame,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FlightComputer {
    config: FlightConfig,
    phase: FlightPhase,
    deployment: DeploymentStatus,
    liftoff_at: Option<Milliseconds>,
    drogue_at: Option<Milliseconds>,
    landing_candidate_since: Option<Milliseconds>,
    telemetry_sequence: u32,
}

impl FlightComputer {
    pub const fn new(config: FlightConfig) -> Self {
        Self {
            config,
            phase: FlightPhase::Boot,
            deployment: DeploymentStatus {
                drogue_commanded: false,
                main_commanded: false,
            },
            liftoff_at: None,
            drogue_at: None,
            landing_candidate_since: None,
            telemetry_sequence: 0,
        }
    }

    pub const fn config(&self) -> FlightConfig {
        self.config
    }

    pub const fn phase(&self) -> FlightPhase {
        self.phase
    }

    pub const fn deployment(&self) -> DeploymentStatus {
        self.deployment
    }

    pub fn arm(&mut self) {
        if self.phase == FlightPhase::Boot {
            self.phase = FlightPhase::Armed;
        }
    }

    pub fn fault(&mut self) {
        self.phase = FlightPhase::Fault;
    }

    pub fn update(&mut self, sample: SensorSample) -> FlightDecision {
        let mut fire_drogue = false;
        let mut fire_main = false;

        match self.phase {
            FlightPhase::Boot | FlightPhase::Fault | FlightPhase::Landed => {}
            FlightPhase::Armed => {
                if self.detect_liftoff(sample) {
                    self.phase = FlightPhase::Boost;
                    self.liftoff_at = Some(sample.time);
                }
            }
            FlightPhase::Boost => {
                if self.is_descending(sample) {
                    self.phase = FlightPhase::Coast;
                }
            }
            FlightPhase::Coast => {
                if self.can_command_drogue(sample) {
                    self.phase = FlightPhase::DrogueDeployed;
                    self.deployment.drogue_commanded = true;
                    self.drogue_at = Some(sample.time);
                    fire_drogue = true;
                }
            }
            FlightPhase::DrogueDeployed => {
                if self.can_command_main(sample) {
                    self.phase = FlightPhase::MainDeployed;
                    self.deployment.main_commanded = true;
                    fire_main = true;
                }
            }
            FlightPhase::MainDeployed => {
                self.update_landing_detection(sample);
            }
        }

        let sequence = self.telemetry_sequence;
        self.telemetry_sequence = self.telemetry_sequence.wrapping_add(1);

        FlightDecision {
            fire_drogue,
            fire_main,
            telemetry: TelemetryFrame::from_sample(sequence, self.phase, self.deployment, sample),
        }
    }

    fn detect_liftoff(&self, sample: SensorSample) -> bool {
        sample
            .baro_altitude
            .is_some_and(|altitude| altitude >= self.config.liftoff_altitude)
            || sample
                .vertical_velocity
                .is_some_and(|velocity| velocity >= self.config.liftoff_velocity)
            || sample
                .acceleration
                .is_some_and(|acceleration| acceleration >= self.config.liftoff_acceleration)
    }

    fn is_descending(&self, sample: SensorSample) -> bool {
        sample
            .vertical_velocity
            .is_some_and(|velocity| velocity.0 < 0)
    }

    fn can_command_drogue(&self, sample: SensorSample) -> bool {
        if self.deployment.drogue_commanded || !self.is_descending(sample) {
            return false;
        }

        self.liftoff_at.is_some_and(|liftoff_at| {
            sample.time.elapsed_since(liftoff_at) >= self.config.apogee_min_time
        })
    }

    fn can_command_main(&self, sample: SensorSample) -> bool {
        if self.deployment.main_commanded {
            return false;
        }

        let low_enough = sample
            .baro_altitude
            .is_some_and(|altitude| altitude <= self.config.main_deploy_altitude);

        let lockout_elapsed = self.drogue_at.is_some_and(|drogue_at| {
            sample.time.elapsed_since(drogue_at) >= self.config.main_deploy_lockout
        });

        low_enough && lockout_elapsed
    }

    fn update_landing_detection(&mut self, sample: SensorSample) {
        let landed_now = sample
            .baro_altitude
            .is_some_and(|altitude| altitude <= self.config.landing_altitude)
            && sample
                .vertical_velocity
                .is_some_and(|velocity| velocity.abs() <= self.config.landing_velocity);

        if !landed_now {
            self.landing_candidate_since = None;
            return;
        }

        let since = *self.landing_candidate_since.get_or_insert(sample.time);
        if sample.time.elapsed_since(since) >= self.config.landing_hold_time {
            self.phase = FlightPhase::Landed;
        }
    }
}

impl Default for FlightComputer {
    fn default() -> Self {
        Self::new(FlightConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(time_ms: u32, altitude_cm: i32, velocity_cm_s: i32) -> SensorSample {
        SensorSample {
            time: Milliseconds(time_ms),
            baro_altitude: Some(Centimeters(altitude_cm)),
            vertical_velocity: Some(CentimetersPerSecond(velocity_cm_s)),
            acceleration: None,
            gps: None,
            battery: None,
        }
    }

    #[test]
    fn does_not_leave_boot_until_armed() {
        let mut computer = FlightComputer::default();

        let decision = computer.update(sample(100, 1_000, 2_000));

        assert_eq!(computer.phase(), FlightPhase::Boot);
        assert!(!decision.fire_drogue);
        assert!(!decision.fire_main);
    }

    #[test]
    fn detects_liftoff_then_commands_drogue_on_descent_after_lockout() {
        let mut computer = FlightComputer::default();
        computer.arm();

        computer.update(sample(100, 600, 1_500));
        assert_eq!(computer.phase(), FlightPhase::Boost);

        computer.update(sample(1_000, 10_000, -50));
        assert_eq!(computer.phase(), FlightPhase::Coast);

        let decision = computer.update(sample(2_000, 9_500, -300));
        assert_eq!(computer.phase(), FlightPhase::DrogueDeployed);
        assert!(decision.fire_drogue);
        assert!(!decision.fire_main);
    }

    #[test]
    fn commands_main_below_configured_altitude_after_drogue_lockout() {
        let mut computer = FlightComputer::default();
        computer.arm();

        computer.update(sample(0, 600, 1_500));
        computer.update(sample(1_600, 20_000, -100));
        computer.update(sample(1_700, 19_000, -200));

        let before_lockout = computer.update(sample(2_000, 14_000, -400));
        assert_eq!(computer.phase(), FlightPhase::DrogueDeployed);
        assert!(!before_lockout.fire_main);

        let after_lockout = computer.update(sample(2_800, 14_000, -400));
        assert_eq!(computer.phase(), FlightPhase::MainDeployed);
        assert!(after_lockout.fire_main);
    }
}
