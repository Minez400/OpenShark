use crate::cli::args::AudioCommand;
use crate::drivers::pipewire_audio::{
    query_pipewire_audio, set_default as pw_set_default, set_volume as pw_set_volume,
    toggle_mute as pw_toggle_mute,
};

pub fn run_audio(action: AudioCommand) -> Result<(), String> {
    match action {
        AudioCommand::Status => {
            let st = query_pipewire_audio();
            if !st.available {
                return Err("PipeWire (`wpctl`) is not available on this system.".to_string());
            }
            println!("PipeWire Headsets & Outputs ({}):", st.sinks.len());
            for s in &st.sinks {
                let def = if s.is_default { "*" } else { " " };
                let mute = if s.muted { " [MUTED]" } else { "" };
                println!(
                    " {def} #{:<3} {:<40} {:>3}%{mute}",
                    s.id, s.name, s.volume_pct
                );
            }
            println!("\nPipeWire Microphones & Inputs ({}):", st.sources.len());
            for m in &st.sources {
                let def = if m.is_default { "*" } else { " " };
                let mute = if m.muted { " [MUTED]" } else { "" };
                println!(
                    " {def} #{:<3} {:<40} {:>3}%{mute}",
                    m.id, m.name, m.volume_pct
                );
            }
            Ok(())
        }
        AudioCommand::Volume { id, percent } => {
            pw_set_volume(id, percent)?;
            println!("Set PipeWire node #{id} volume to {}%.", percent.min(150));
            Ok(())
        }
        AudioCommand::Mute { id } => {
            pw_toggle_mute(id)?;
            println!("Toggled mute on PipeWire node #{id}.");
            Ok(())
        }
        AudioCommand::Default { id } => {
            pw_set_default(id)?;
            println!("Set PipeWire node #{id} as default.");
            Ok(())
        }
    }
}
