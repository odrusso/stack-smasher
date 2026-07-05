use crate::{
    flight::{FlightComputer, FlightDecision, SensorSample},
    telemetry::TelemetryFrame,
};

pub trait PyroChannels {
    type Error;

    fn fire_drogue(&mut self) -> Result<(), Self::Error>;

    fn fire_main(&mut self) -> Result<(), Self::Error>;
}

pub trait TelemetryPublisher {
    type Error;

    fn publish(&mut self, frame: &TelemetryFrame) -> Result<(), Self::Error>;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StepError<PyroError, TelemetryError> {
    Pyro(PyroError),
    Telemetry(TelemetryError),
}

pub fn step<P, T>(
    computer: &mut FlightComputer,
    sample: SensorSample,
    pyro: &mut P,
    telemetry: &mut T,
) -> Result<FlightDecision, StepError<P::Error, T::Error>>
where
    P: PyroChannels,
    T: TelemetryPublisher,
{
    let decision = computer.update(sample);

    if decision.fire_drogue {
        pyro.fire_drogue().map_err(StepError::Pyro)?;
    }

    if decision.fire_main {
        pyro.fire_main().map_err(StepError::Pyro)?;
    }

    telemetry
        .publish(&decision.telemetry)
        .map_err(StepError::Telemetry)?;

    Ok(decision)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        flight::FlightConfig,
        units::{Centimeters, CentimetersPerSecond, Milliseconds},
    };
    use core::convert::Infallible;

    #[derive(Default)]
    struct MockPyro {
        drogue: u8,
        main: u8,
    }

    impl PyroChannels for MockPyro {
        type Error = Infallible;

        fn fire_drogue(&mut self) -> Result<(), Self::Error> {
            self.drogue += 1;
            Ok(())
        }

        fn fire_main(&mut self) -> Result<(), Self::Error> {
            self.main += 1;
            Ok(())
        }
    }

    #[derive(Default)]
    struct MockTelemetry {
        published: u8,
    }

    impl TelemetryPublisher for MockTelemetry {
        type Error = Infallible;

        fn publish(&mut self, _frame: &TelemetryFrame) -> Result<(), Self::Error> {
            self.published += 1;
            Ok(())
        }
    }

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
    fn step_uses_statically_bound_mocks() {
        let mut computer = FlightComputer::new(FlightConfig::default());
        computer.arm();
        let mut pyro = MockPyro::default();
        let mut telemetry = MockTelemetry::default();

        step(
            &mut computer,
            sample(0, 600, 1_500),
            &mut pyro,
            &mut telemetry,
        )
        .unwrap();
        step(
            &mut computer,
            sample(1_600, 10_000, -100),
            &mut pyro,
            &mut telemetry,
        )
        .unwrap();
        step(
            &mut computer,
            sample(1_700, 9_500, -200),
            &mut pyro,
            &mut telemetry,
        )
        .unwrap();

        assert_eq!(pyro.drogue, 1);
        assert_eq!(pyro.main, 0);
        assert_eq!(telemetry.published, 3);
    }
}
