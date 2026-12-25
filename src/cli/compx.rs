use crate::cli::args::CompXCommand;
use crate::drivers::compx::{CompXDriver, REG_POLLING_RATE};
use crate::model::x6_state::{LodDistance, PollingRate};

pub fn run_compx(action: CompXCommand) -> Result<(), String> {
    match action {
        CompXCommand::Status => {
            let drv = CompXDriver::connect_first()?;
            println!("CompX Mouse: {} [{}]", drv.spec.display_name(), drv.spec.id);
            if let Ok(bat) = drv.read_battery() {
                let mv = bat
                    .voltage_mv
                    .map(|v| format!(" ({v} mV)"))
                    .unwrap_or_default();
                println!(
                    "Battery: {}% ({}){mv}",
                    bat.percent,
                    if bat.charging {
                        "Charging"
                    } else {
                        "Discharging"
                    }
                );
            }
            if let Ok(rate_raw) = drv.read_register_pair(REG_POLLING_RATE) {
                println!("Polling Rate: {} Hz", PollingRate::from_wire(rate_raw).hz());
            }
            Ok(())
        }
        CompXCommand::SetRate { hz } => {
            let rate = match hz {
                125 => PollingRate::Hz125,
                250 => PollingRate::Hz250,
                500 => PollingRate::Hz500,
                1000 => PollingRate::Hz1000,
                2000 => PollingRate::Hz2000,
                4000 => PollingRate::Hz4000,
                8000 => PollingRate::Hz8000,
                other => return Err(format!("Unsupported CompX polling rate: {other} Hz")),
            };
            let drv = CompXDriver::connect_first()?;
            drv.set_polling_rate(rate)?;
            println!(
                "Set {} polling rate to {} Hz.",
                drv.spec.display_name(),
                rate.hz()
            );
            Ok(())
        }
        CompXCommand::SetLod { code } => {
            let lod = match code {
                0 => LodDistance::Mm07,
                2 => LodDistance::Mm2,
                _ => LodDistance::Mm1,
            };
            let drv = CompXDriver::connect_first()?;
            drv.set_lod(lod)?;
            println!("Set {} LOD to {}.", drv.spec.display_name(), lod.label());
            Ok(())
        }
        CompXCommand::SetDebounce { ms } => {
            let drv = CompXDriver::connect_first()?;
            drv.set_debounce_ms(ms)?;
            println!("Set {} debounce to {ms} ms.", drv.spec.display_name());
            Ok(())
        }
        CompXCommand::SetSensor {
            motion_sync,
            angle_snap,
            ripple,
        } => {
            let drv = CompXDriver::connect_first()?;
            drv.set_sensor_flags(motion_sync, angle_snap, ripple)?;
            println!(
                "Updated {} sensor flags (MotionSync={motion_sync}, AngleSnap={angle_snap}, Ripple={ripple}).",
                drv.spec.display_name()
            );
            Ok(())
        }
    }
}
