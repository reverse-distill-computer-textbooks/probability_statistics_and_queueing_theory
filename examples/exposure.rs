//! Fit finite-pool exponential hazards from event counts and risk-set exposure.
#[derive(Clone, Copy)]
pub enum Event {
    Fail,
    Repair,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Exposure {
    pub failures: u64,
    pub repairs: u64,
    pub up_component_time: u128,
    pub busy_repair_time: u64,
}

impl Exposure {
    pub fn rates(&self) -> (Option<f64>, Option<f64>) {
        (
            (self.up_component_time != 0)
                .then(|| self.failures as f64 / self.up_component_time as f64),
            (self.busy_repair_time != 0)
                .then(|| self.repairs as f64 / self.busy_repair_time as f64),
        )
    }
}

/// Fixed window [0, horizon); tied events use input order. Censored time counts.
pub fn fit(population: u64, mut down: u64, horizon: u64, events: &[(u64, Event)])
    -> Result<Exposure, &'static str>
{
    if population == 0 || down > population || horizon == 0 {
        return Err("invalid population, initial state or horizon");
    }
    let (mut previous, mut busy, mut failures, mut repairs) = (0, 0, 0, 0);
    let mut up = 0u128;
    for &(instant, kind) in events {
        if instant < previous || instant >= horizon {
            return Err("events must be ordered inside [0, horizon)");
        }
        let elapsed = instant - previous;
        up += u128::from(elapsed) * u128::from(population - down);
        if down > 0 { busy += elapsed; }
        match kind {
            Event::Fail if down < population => { down += 1; failures += 1; }
            Event::Repair if down > 0 => { down -= 1; repairs += 1; }
            _ => return Err("invalid transition"),
        }
        previous = instant;
    }
    up += u128::from(horizon - previous) * u128::from(population - down);
    if down > 0 { busy += horizon - previous; }
    Ok(Exposure { failures, repairs, up_component_time: up, busy_repair_time: busy })
}

fn main() {
    use Event::*;
    let x = fit(3, 0, 10, &[(2, Fail), (3, Fail), (5, Repair), (7, Repair), (9, Fail)]).unwrap();
    let (failure, repair) = x.rates();
    println!("failures {} in {} up-component ticks: {:.6} per component per tick",
             x.failures, x.up_component_time, failure.unwrap());
    println!("repairs {} in {} busy-server ticks: {:.6} per busy server per tick",
             x.repairs, x.busy_repair_time, repair.unwrap());
}

#[cfg(test)]
mod tests {
    use super::{fit, Event, Event::*, Exposure};

    #[test]
    fn hand_fixture_and_rejection() {
        let x = fit(3, 0, 10, &[(2, Fail), (3, Fail), (5, Repair), (7, Repair), (9, Fail)]).unwrap();
        assert_eq!(x, Exposure { failures: 3, repairs: 2, up_component_time: 22, busy_repair_time: 6 });
        assert_eq!(x.rates(), (Some(3.0 / 22.0), Some(1.0 / 3.0)));
        assert_eq!(fit(1, 0, 10, &[]).unwrap().rates(), (Some(0.0), None));
        assert!(fit(1, 0, 5, &[(5, Fail)]).is_err());
        assert!(fit(1, 0, 5, &[(1, Repair)]).is_err());
        assert!(fit(1, 1, 5, &[(1, Fail)]).is_err());
        assert!(fit(1, 0, 5, &[(3, Fail), (2, Repair)]).is_err());
    }

    #[test]
    fn against_per_tick_reference() {
        let mut valid = 0;
        for population in 1..=3 {
            for start in 0..=population {
                for mut code in 0..3u32.pow(6) {
                    let mut events: Vec<(u64, Event)> = Vec::new();
                    let (mut down, mut up, mut busy) = (start, 0, 0);
                    let mut legal = true;
                    for t in 0..6 {
                        match code % 3 {
                            0 => (),
                            1 if down < population => { down += 1; events.push((t, Fail)); }
                            2 if down > 0 => { down -= 1; events.push((t, Repair)); }
                            _ => { legal = false; break; }
                        }
                        code /= 3;
                        up += u128::from(population-down);
                        busy += if down > 0 { 1 } else { 0 };
                    }
                    if legal {
                        let x = fit(population, start, 6, &events).unwrap();
                        assert_eq!((x.up_component_time,x.busy_repair_time),(up,busy));
                        valid += 1;
                    }
                }
            }
        }
        assert_eq!(valid, 1925);
    }
}
