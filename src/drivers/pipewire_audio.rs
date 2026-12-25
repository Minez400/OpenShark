use std::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioNodeKind {
    Sink,
    Source,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioNode {
    pub id: u32,
    pub name: String,
    pub kind: AudioNodeKind,
    pub volume_pct: u16,
    pub muted: bool,
    pub is_default: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PipeWireAudioState {
    pub available: bool,
    pub sinks: Vec<AudioNode>,
    pub sources: Vec<AudioNode>,
}

/// Parses `wpctl status` output into structured Sink (headset/speaker) and Source (mic) nodes.
pub fn parse_wpctl_status(output: &str) -> PipeWireAudioState {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Section {
        Other,
        Audio,
        Sinks,
        Sources,
    }

    let mut state = PipeWireAudioState {
        available: true,
        sinks: Vec::new(),
        sources: Vec::new(),
    };
    let mut section = Section::Other;

    for raw_line in output.lines() {
        let trimmed = raw_line.trim();
        if trimmed == "Audio" {
            section = Section::Audio;
            continue;
        }
        if matches!(trimmed, "Video" | "Settings") {
            section = Section::Other;
            continue;
        }
        if section == Section::Other {
            continue;
        }

        let cleaned = raw_line.trim_start_matches([' ', '\t', '│', '├', '└', '─']);

        if cleaned.starts_with("Sinks:") {
            section = Section::Sinks;
            continue;
        }
        if cleaned.starts_with("Sources:") {
            section = Section::Sources;
            continue;
        }
        if cleaned.starts_with("Devices:")
            || cleaned.starts_with("Filters:")
            || cleaned.starts_with("Streams:")
        {
            section = Section::Audio;
            continue;
        }

        let kind = match section {
            Section::Sinks => AudioNodeKind::Sink,
            Section::Sources => AudioNodeKind::Source,
            _ => continue,
        };

        if let Some(node) = parse_wpctl_node_line(cleaned, kind) {
            match kind {
                AudioNodeKind::Sink => state.sinks.push(node),
                AudioNodeKind::Source => state.sources.push(node),
            }
        }
    }

    state
}

fn parse_wpctl_node_line(line: &str, kind: AudioNodeKind) -> Option<AudioNode> {
    let mut s = line.trim();
    if s.is_empty() {
        return None;
    }
    let is_default = if let Some(rest) = s.strip_prefix('*') {
        s = rest.trim_start();
        true
    } else {
        false
    };

    let dot_idx = s.find('.')?;
    let id: u32 = s[..dot_idx].trim().parse().ok()?;
    let after_id = s[dot_idx + 1..].trim();

    let (name_part, meta_part) = if let Some(br_idx) = after_id.rfind('[')
        && after_id[br_idx..].contains("vol:")
    {
        (after_id[..br_idx].trim(), &after_id[br_idx..])
    } else {
        (after_id, "")
    };

    let mut volume_pct = 100u16;
    let muted = meta_part.contains("MUTED");
    if let Some(vol_pos) = meta_part.find("vol:") {
        let rest = meta_part[vol_pos + 4..].trim_start();
        let num_str: String = rest
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        if let Ok(v) = num_str.parse::<f32>() {
            volume_pct = (v * 100.0).round().clamp(0.0, 200.0) as u16;
        }
    }

    if name_part.is_empty() {
        return None;
    }

    Some(AudioNode {
        id,
        name: name_part.to_string(),
        kind,
        volume_pct,
        muted,
        is_default,
    })
}

/// Queries live Linux PipeWire audio sinks & sources via `wpctl status`.
pub fn query_pipewire_audio() -> PipeWireAudioState {
    let Ok(out) = Command::new("wpctl").arg("status").output() else {
        return PipeWireAudioState::default();
    };
    if !out.status.success() {
        return PipeWireAudioState::default();
    }
    let text = String::from_utf8_lossy(&out.stdout);
    parse_wpctl_status(&text)
}

pub fn set_volume(node_id: u32, pct: u16) -> Result<(), String> {
    let clamped = pct.min(150);
    let status = Command::new("wpctl")
        .args(["set-volume", &node_id.to_string(), &format!("{clamped}%")])
        .status()
        .map_err(|e| format!("wpctl set-volume failed: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("wpctl set-volume exited with {status}"))
    }
}

pub fn toggle_mute(node_id: u32) -> Result<(), String> {
    let status = Command::new("wpctl")
        .args(["set-mute", &node_id.to_string(), "toggle"])
        .status()
        .map_err(|e| format!("wpctl set-mute failed: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("wpctl set-mute exited with {status}"))
    }
}

pub fn set_default(node_id: u32) -> Result<(), String> {
    let status = Command::new("wpctl")
        .args(["set-default", &node_id.to_string()])
        .status()
        .map_err(|e| format!("wpctl set-default failed: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("wpctl set-default exited with {status}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pipewire_sinks_and_sources_cleanly() {
        let sample = "\
Audio
 ├─ Devices:
 │      44. Fuxi-H3                             [alsa]
 │
 ├─ Sinks:
 │  *   51. Fuxi-H3  Estéreo analógico        [vol: 0.70]
 │      56. SF-VOICE [USB Audio]               [vol: 0.40 MUTED]
 │      61. Monitor [HDMI]
 │
 ├─ Sources:
 │  *   52. Fuxi-H3  Mono                       [vol: 1.00]
 │      57. SF-VOICE Mono                       [vol: 0.85]
 │
 └─ Streams:

Video
 ├─ Sinks:
 │      99. Dummy Video Sink
";
        let st = parse_wpctl_status(sample);
        assert!(st.available);
        assert_eq!(st.sinks.len(), 3);
        assert_eq!(st.sources.len(), 2);
        assert_eq!(st.sinks[0].id, 51);
        assert!(st.sinks[0].is_default);
        assert_eq!(st.sinks[0].volume_pct, 70);
        assert!(!st.sinks[0].muted);
        assert_eq!(st.sinks[1].id, 56);
        assert_eq!(st.sinks[1].name, "SF-VOICE [USB Audio]");
        assert!(st.sinks[1].muted);
        assert_eq!(st.sinks[1].volume_pct, 40);
        assert_eq!(st.sinks[2].name, "Monitor [HDMI]");
        assert_eq!(st.sources[1].id, 57);
        assert_eq!(st.sources[1].volume_pct, 85);
    }
}
