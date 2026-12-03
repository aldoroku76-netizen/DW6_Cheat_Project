use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatternByte {
    Exact(u8),
    Wildcard,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CheatSpec {
    pub key: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub category: &'static str,
    pub hotkey: &'static str,
    pub note: Option<&'static str>,
    #[serde(skip)]
    pub pattern: &'static [PatternByte],
    #[serde(skip)]
    pub hook_size: usize,
    #[serde(skip)]
    pub payload: &'static [u8],
}

use PatternByte::{Exact as B, Wildcard as W};

pub const CHEAT_SPECS: &[CheatSpec] = &[
    CheatSpec {
        key: "hp",
        name: "Infinite Health (HP)",
        description: "Syncs current HP to max before damage check",
        category: "combat",
        hotkey: "F1",
        note: None,
        pattern: &[
            B(0x0F), B(0x2F), B(0x86), B(0x04), B(0x01), B(0x00), B(0x00),
            B(0x77), W,
            B(0x5B), B(0x8D), B(0x86), B(0x98), B(0x00), B(0x00), B(0x00),
        ],
        hook_size: 7,
        payload: &[
            0xF3, 0x0F, 0x10, 0x86, 0x00, 0x01, 0x00, 0x00,
            0xF3, 0x0F, 0x11, 0x86, 0x04, 0x01, 0x00, 0x00,
            0x0F, 0x2F, 0x86, 0x04, 0x01, 0x00, 0x00,
        ],
    },
    CheatSpec {
        key: "musou",
        name: "Infinite Musou",
        description: "Locks active Musou gauge to maximum capacity",
        category: "combat",
        hotkey: "F2",
        note: None,
        pattern: &[
            B(0xF3), B(0x0F), B(0x10), B(0x84), B(0x02), W, W, W, W,
            B(0xF3), B(0x0F), B(0x10), B(0x8C), B(0x02), W, W, W, W,
            B(0x8D), B(0x84), B(0x02), W, W, W, W,
        ],
        hook_size: 9,
        payload: &[
            0xF3, 0x0F, 0x10, 0x84, 0x02, 0x3C, 0x0F, 0x00, 0x00,
            0xF3, 0x0F, 0x11, 0x84, 0x02, 0x40, 0x0F, 0x00, 0x00,
        ],
    },
    CheatSpec {
        key: "renbu",
        name: "Full Renbu Gauge",
        description: "Pins Renbu gauge at 1000.0 float for continuous combos",
        category: "combat",
        hotkey: "F3",
        note: Some("Hit an enemy once after enabling (needs rank)"),
        pattern: &[
            B(0xF3), B(0x0F), B(0x10), B(0x85), B(0x18), B(0x01), B(0x00), B(0x00),
            B(0x75), W,
            B(0xF3), B(0x0F), B(0x2C), B(0xC0),
        ],
        hook_size: 8,
        payload: &[
            0xC7, 0x85, 0x18, 0x01, 0x00, 0x00, 0x00, 0x00, 0x7A, 0x44,
            0xF3, 0x0F, 0x10, 0x85, 0x18, 0x01, 0x00, 0x00,
        ],
    },
    CheatSpec {
        key: "level",
        name: "Instant Max Level / EXP",
        description: "Writes 99,999 EXP on next experience update",
        category: "progression",
        hotkey: "F4",
        note: None,
        pattern: &[
            B(0x89), B(0x86), B(0x98), B(0x00), B(0x00), B(0x00), B(0x5E), B(0x5B),
        ],
        hook_size: 6,
        payload: &[
            0xB8, 0x9F, 0x86, 0x01, 0x00,
            0x89, 0x86, 0x98, 0x00, 0x00, 0x00,
        ],
    },
    CheatSpec {
        key: "weapon",
        name: "Max Highlighted Weapon",
        description: "Sets Atk 100, Ice element, and all 5 weapon effects",
        category: "progression",
        hotkey: "F5",
        note: Some("Highlight a weapon in Armory to apply"),
        pattern: &[
            B(0x8B), B(0x8E), B(0x60), B(0x0E), B(0x00), B(0x00),
            B(0x8B), B(0x19), B(0x0F), B(0x85),
        ],
        hook_size: 6,
        payload: &[
            0x8B, 0x8E, 0x60, 0x0E, 0x00, 0x00,
            0x85, 0xC9,
            0x74, 0x15,
            0xC7, 0x41, 0x04, 0x64, 0x00, 0x00, 0x00,
            0xC7, 0x41, 0x08, 0x01, 0x00, 0x00, 0x00,
            0xC7, 0x41, 0x0C, 0x1F, 0x00, 0x00, 0x00,
        ],
    },
    CheatSpec {
        key: "horse",
        name: "Max Highlighted Horse",
        description: "Maxes EXP, Speed/Jump/Power/Charge/Stamina, and skills",
        category: "progression",
        hotkey: "F6",
        note: Some("Highlight a horse in Stable to apply"),
        pattern: &[
            B(0x8B), B(0x4A), B(0x18), B(0xF2), B(0x0F), B(0x5A), B(0xC0), B(0x33), B(0xC0),
        ],
        hook_size: 7,
        payload: &[
            0x8B, 0x4A, 0x18,
            0xC7, 0x42, 0x18, 0x9F, 0x86, 0x01, 0x00,
            0xC7, 0x42, 0x28, 0xF4, 0x01, 0x00, 0x00,
            0xC7, 0x42, 0x2C, 0xF4, 0x01, 0x00, 0x00,
            0xC7, 0x42, 0x30, 0xF4, 0x01, 0x00, 0x00,
            0xC7, 0x42, 0x34, 0xF4, 0x01, 0x00, 0x00,
            0xC7, 0x42, 0x38, 0xF4, 0x01, 0x00, 0x00,
            0xC7, 0x42, 0x24, 0xFF, 0x00, 0x00, 0x00,
        ],
    },
];

pub fn find_spec(key: &str) -> Option<&'static CheatSpec> {
    CHEAT_SPECS.iter().find(|spec| spec.key == key)
}

/// Scans an in-memory byte slice for an AOB pattern supporting wildcards.
/// Treats every byte literally so regex meta-bytes like `0x5B` (`[`) never misbehave.
pub fn scan_aob_bytes(haystack: &[u8], pattern: &[PatternByte]) -> Option<usize> {
    if pattern.is_empty() || haystack.len() < pattern.len() {
        return None;
    }

    let first = pattern[0];
    let limit = haystack.len() - pattern.len();

    for offset in 0..=limit {
        if let B(expected) = first {
            if haystack[offset] != expected {
                continue;
            }
        }

        let mut matched = true;
        for (i, pb) in pattern.iter().enumerate().skip(1) {
            if let B(expected) = pb {
                if haystack[offset + i] != *expected {
                    matched = false;
                    break;
                }
            }
        }

        if matched {
            return Some(offset);
        }
    }

    None
}

/// Builds the x86 code-cave buffer (`payload + E9 rel32` back to `target_addr + hook_size`)
/// and the hook patch (`E9 rel32 + NOPs` of length `hook_size`).
pub fn build_cave_and_hook(
    target_addr: usize,
    cave_addr: usize,
    hook_size: usize,
    payload: &[u8],
) -> Result<(Vec<u8>, Vec<u8>), String> {
    if hook_size < 5 {
        return Err(format!("hook_size {hook_size} is smaller than 5-byte near jmp"));
    }

    let return_addr = target_addr + hook_size;
    let cave_jmp_origin = cave_addr + payload.len() + 5;
    let jmp_back_offset = (return_addr as isize) - (cave_jmp_origin as isize);
    let jmp_back_i32 = i32::try_from(jmp_back_offset)
        .map_err(|_| "Jump-back distance exceeds 32-bit signed rel32 range".to_string())?;

    let mut cave_code = Vec::with_capacity(payload.len() + 5);
    cave_code.extend_from_slice(payload);
    cave_code.push(0xE9);
    cave_code.extend_from_slice(&jmp_back_i32.to_le_bytes());

    let jmp_to_cave_offset = (cave_addr as isize) - ((target_addr + 5) as isize);
    let jmp_to_cave_i32 = i32::try_from(jmp_to_cave_offset)
        .map_err(|_| "Jump-to-cave distance exceeds 32-bit signed rel32 range".to_string())?;

    let mut hook_patch = Vec::with_capacity(hook_size);
    hook_patch.push(0xE9);
    hook_patch.extend_from_slice(&jmp_to_cave_i32.to_le_bytes());
    hook_patch.resize(hook_size, 0x90);

    Ok((cave_code, hook_patch))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aob_scanner_handles_exact_wildcards_and_regex_metabytes() {
        let mut memory = vec![0x90u8; 64];
        // Embed HP pattern containing 0x5B ('['), 0x2F, 0x77, wildcard byte 0x1A
        let sample = [
            0x0F, 0x2F, 0x86, 0x04, 0x01, 0x00, 0x00, 0x77, 0x1A, 0x5B, 0x8D, 0x86, 0x98, 0x00,
            0x00, 0x00,
        ];
        memory[19..19 + sample.len()].copy_from_slice(&sample);

        let hp = find_spec("hp").expect("hp spec must exist");
        assert_eq!(scan_aob_bytes(&memory, hp.pattern), Some(19));

        memory[19 + 9] = 0x5C; // break 0x5B byte
        assert_eq!(scan_aob_bytes(&memory, hp.pattern), None);
    }

    #[test]
    fn aob_scanner_handles_musou_multi_wildcard_pattern() {
        let musou = find_spec("musou").expect("musou spec must exist");
        let mut memory = vec![0xCCu8; 40];
        let bytes = [
            0xF3, 0x0F, 0x10, 0x84, 0x02, 0x11, 0x22, 0x33, 0x44,
            0xF3, 0x0F, 0x10, 0x8C, 0x02, 0xAA, 0xBB, 0xCC, 0xDD,
            0x8D, 0x84, 0x02, 0x01, 0x02, 0x03, 0x04,
        ];
        memory[5..5 + bytes.len()].copy_from_slice(&bytes);
        assert_eq!(scan_aob_bytes(&memory, musou.pattern), Some(5));
    }

    #[test]
    fn build_cave_and_hook_produces_exact_rel32_and_nop_padding() {
        let target = 0x0045_1000usize;
        let cave = 0x0200_0000usize;
        let payload = [0x90u8, 0x90, 0x90];
        let hook_size = 7usize;

        let (cave_code, hook_patch) =
            build_cave_and_hook(target, cave, hook_size, &payload).expect("valid x86 offsets");

        assert_eq!(hook_patch.len(), 7);
        assert_eq!(hook_patch[0], 0xE9);
        let rel_to_cave = i32::from_le_bytes(hook_patch[1..5].try_into().unwrap());
        assert_eq!(
            (target as isize + 5 + rel_to_cave as isize) as usize,
            cave
        );
        assert_eq!(&hook_patch[5..7], &[0x90, 0x90]);

        assert_eq!(cave_code.len(), payload.len() + 5);
        assert_eq!(cave_code[payload.len()], 0xE9);
        let rel_back = i32::from_le_bytes(
            cave_code[payload.len() + 1..payload.len() + 5]
                .try_into()
                .unwrap(),
        );
        assert_eq!(
            (cave as isize + payload.len() as isize + 5 + rel_back as isize) as usize,
            target + hook_size
        );
    }

    #[test]
    fn all_six_cheat_specs_have_valid_hook_sizes() {
        assert_eq!(CHEAT_SPECS.len(), 6);
        for spec in CHEAT_SPECS {
            assert!(spec.hook_size >= 5, "{} hook_size < 5", spec.key);
            assert!(!spec.payload.is_empty(), "{} payload empty", spec.key);
            assert!(!spec.pattern.is_empty(), "{} pattern empty", spec.key);
        }
    }
}
