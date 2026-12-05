//! Whether this machine is running on its battery.
//!
//! The plan asks for one behaviour: a scheduled full inventory may wait while the machine
//! is on battery, if the person asked for that (`docs/PLAN.md` §6.5). It is off by default,
//! because a ranger that silently stops noticing things on a laptop is a ranger that lies
//! by omission.
//!
//! The reading is [`vn_platform::power`]'s: sysfs on Linux, `pmset` on macOS and the CIM
//! provider on Windows, behind a short cache. That is the whole change this adapter makes —
//! ranger used to answer "cannot tell" on two of the three systems.

/// Whether a reading is a discharging battery.
///
/// `false` when there is no battery, when it is charging, and when this platform cannot
/// tell. The only cost of a wrong `false` is a scan that runs; the cost of a wrong `true`
/// is a scan that never does.
fn is_discharging(battery: Option<vn_platform::power::Battery>) -> bool {
    matches!(
        battery,
        Some(battery) if battery.state == vn_platform::power::BatteryState::Discharging
    )
}

/// Whether the machine is running on a discharging battery right now.
#[must_use]
pub fn on_battery() -> bool {
    is_discharging(vn_platform::power::battery())
}

#[cfg(test)]
mod tests {
    use super::*;
    use vn_platform::power::{Battery, BatteryState};

    #[test]
    fn only_a_discharging_battery_postpones_a_scan() {
        let battery = |state| {
            Some(Battery {
                percent: Some(40),
                state,
            })
        };
        assert!(is_discharging(battery(BatteryState::Discharging)));
        assert!(!is_discharging(battery(BatteryState::Charging)));
        assert!(!is_discharging(battery(BatteryState::Full)));
        assert!(!is_discharging(battery(BatteryState::Unknown)));
        assert!(!is_discharging(None), "a desktop is not on a battery");
    }
}
