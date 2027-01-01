use std::{env, fs, path::PathBuf};

use serde_json::Value;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=tuning-pending.json");

    if let Err(error) = apply_pending_tuning() {
        panic!("could not apply pending tuning values: {error}");
    }
}

fn apply_pending_tuning() -> Result<(), String> {
    let manifest_dir = PathBuf::from(
        env::var_os("CARGO_MANIFEST_DIR").ok_or("Cargo did not set CARGO_MANIFEST_DIR")?,
    );
    let pending_path = manifest_dir.join("tuning-pending.json");
    if !pending_path.exists() {
        return Ok(());
    }

    let pending = fs::read_to_string(&pending_path)
        .map_err(|error| format!("could not read {}: {error}", pending_path.display()))?;
    if pending.trim().is_empty() {
        return Ok(());
    }

    let values: Value = serde_json::from_str(&pending)
        .map_err(|error| format!("invalid JSON in {}: {error}", pending_path.display()))?;
    let values = values
        .as_object()
        .ok_or("pending tuning data must be a JSON object")?;

    let defaults_path = manifest_dir.join("src/tuning.rs");
    let original_defaults = fs::read_to_string(&defaults_path)
        .map_err(|error| format!("could not read {}: {error}", defaults_path.display()))?;
    let mut defaults = original_defaults.clone();

    for (key, value) in values {
        let constant = match key.as_str() {
            "player_speed" => "PLAYER_SPEED_DEFAULT",
            "player_health" => "PLAYER_HEALTH_DEFAULT",
            "camera_viewport_width" => "CAMERA_VIEWPORT_WIDTH_DEFAULT",
            "player_animation_eccentricity" => "PLAYER_ANIMATION_ECCENTRICITY_DEFAULT",
            "player_animation_scale" => "PLAYER_ANIMATION_SCALE_DEFAULT",
            "player_animation_offset_x" => "PLAYER_ANIMATION_OFFSET_X_DEFAULT",
            "player_animation_offset_y" => "PLAYER_ANIMATION_OFFSET_Y_DEFAULT",
            "player_animation_follow_speed" => "PLAYER_ANIMATION_FOLLOW_SPEED_DEFAULT",
            _ => return Err(format!("unknown tuning key: {key}")),
        };
        let number = value
            .as_f64()
            .ok_or_else(|| format!("{key} must have a numeric value"))?;
        let number = number as f32;
        if !number.is_finite() {
            return Err(format!("{key} must be a finite f32 value"));
        }
        defaults = replace_default(&defaults, constant, number)?;
    }

    if defaults != original_defaults {
        fs::write(&defaults_path, defaults)
            .map_err(|error| format!("could not update {}: {error}", defaults_path.display()))?;
    }

    fs::write(&pending_path, "")
        .map_err(|error| format!("could not clear {}: {error}", pending_path.display()))?;
    println!(
        "cargo:warning=Applied {} tuning value(s) to src/tuning.rs",
        values.len()
    );
    Ok(())
}

fn replace_default(source: &str, constant: &str, value: f32) -> Result<String, String> {
    let prefix = format!("pub const {constant}: f32 = ");
    let literal = format!("{value:?}");
    let mut result = String::with_capacity(source.len());
    let mut replacements = 0;

    for line in source.split_inclusive('\n') {
        let content = line.strip_suffix('\n').unwrap_or(line);
        let (content, newline) = match content.strip_suffix('\r') {
            Some(content) => (content, "\r\n"),
            None if line.ends_with('\n') => (content, "\n"),
            None => (content, ""),
        };

        if let Some(current_value) = content.strip_prefix(&prefix) {
            if !current_value.ends_with(';') || replacements > 0 {
                return Err(format!("invalid or duplicate declaration for {constant}"));
            }
            result.push_str(&prefix);
            result.push_str(&literal);
            result.push(';');
            result.push_str(newline);
            replacements += 1;
        } else {
            result.push_str(line);
        }
    }

    if replacements != 1 {
        return Err(format!(
            "expected one declaration for {constant}, found {replacements}"
        ));
    }
    Ok(result)
}
