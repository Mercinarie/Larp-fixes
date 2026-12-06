//! Switches for the fixes taken from the community fork (see
//! `NOTES-community-fixes.md` at the repository root). Each is off unless
//! its environment variable is `1`, `on`, `true` or `yes`; with all of them
//! off the layer runs as the original build. Each is read once.

use std::sync::OnceLock;

/// Whether the environment variable `name` turns a switch on.
fn on(name: &str) -> bool {
    std::env::var(name).is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "on" | "true" | "yes"))
}

/// `LARP_VIEW_PADDING_CLEANUP`: the unused words of a view of placed memory
/// are zeroed before the view is looked up (`crate::descriptor::without_padding`),
/// so a view the title creates again is the same view, not a new one kept
/// for the run.
pub fn view_padding_cleanup() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| on("LARP_VIEW_PADDING_CLEANUP"))
}

/// `LARP_SWEEP_NO_SETTLE`: with the present sent ahead, the sweep of idle
/// views and host copies runs with flights in the air (staged views asked
/// for 12 idle frames more) instead of settling every flight for it every
/// few seconds (`crate::host`, `SWEEP_SETTLE_MS`).
pub fn sweep_no_settle() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| on("LARP_SWEEP_NO_SETTLE"))
}

/// `LARP_KEEP_ALL`: every graphics pipeline the layer makes is kept, as if
/// a draw had asked for it (`crate::pipeline::make`): none is made only for
/// its blob and released, so none is made again on the title's thread when
/// a draw first asks for it. Costs the memory of every pipeline made.
pub fn keep_all() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| on("LARP_KEEP_ALL"))
}

/// One log line per switch, saying whether it is on. Called at the start
/// of a run.
pub fn log_switches() {
    tracing::info!(
        "community fix: LARP_VIEW_PADDING_CLEANUP (zero the unused words of placed views) is {}",
        if view_padding_cleanup() { "ON" } else { "off" }
    );
    tracing::info!(
        "community fix: LARP_SWEEP_NO_SETTLE (sweep idle views without stopping the queues) is {}",
        if sweep_no_settle() { "ON" } else { "off" }
    );
    tracing::info!(
        "community fix: LARP_KEEP_ALL (keep every compiled graphics pipeline) is {}",
        if keep_all() { "ON" } else { "off" }
    );
}

#[cfg(test)]
mod tests {
    use crate::descriptor::padding_zeroed;

    #[test]
    fn padding_zeroed_keeps_the_words_read() {
        // A 2D shader view: words 0-2, the union's first four words (4-7)
        // and the address (10, 11) are kept; the rest is zeroed.
        let resource: [u32; 14] = std::array::from_fn(|i| 0x100 + i as u32);
        let mut desc: [u32; 16] = std::array::from_fn(|i| 0x200 + i as u32);
        desc[1] = 4;
        let (r, d) = padding_zeroed(false, resource, desc);
        assert_eq!((r[1], r[13]), (0, 0));
        assert_eq!(r[2..13], resource[2..13]);
        assert_eq!(d[..3], desc[..3]);
        assert_eq!(d[3], 0);
        assert_eq!(d[4..8], desc[4..8]);
        assert_eq!(d[8..10], [0, 0]);
        assert_eq!(d[10..12], desc[10..12]);
        assert_eq!(d[12..], [0; 4]);
    }

    #[test]
    fn padding_zeroed_unordered_buffer_and_unknown() {
        let resource = [7u32; 14];
        let mut desc: [u32; 16] = std::array::from_fn(|i| 0x300 + i as u32);
        // Buffer: the union's seven words (2-8) kept, word 9 zeroed.
        desc[1] = 1;
        let (_, d) = padding_zeroed(true, resource, desc);
        assert_eq!(d[..9], desc[..9]);
        assert_eq!(d[9], 0);
        assert_eq!(d[10..12], desc[10..12]);
        // An unknown dimension keeps its whole union.
        desc[1] = 99;
        let (_, d) = padding_zeroed(true, resource, desc);
        assert_eq!(d[..12], desc[..12]);
        // The same view with other stack bytes comes out the same.
        let mut other = desc;
        other[1] = 4;
        desc[1] = 4;
        other[9] = 0xdead;
        other[14] = 0xbeef;
        assert_eq!(padding_zeroed(true, resource, desc), padding_zeroed(true, resource, other));
    }

    #[test]
    fn switches_are_off_by_default() {
        // The test runner sets none of them.
        if std::env::var_os("LARP_VIEW_PADDING_CLEANUP").is_none() {
            assert!(!super::view_padding_cleanup());
        }
        if std::env::var_os("LARP_SWEEP_NO_SETTLE").is_none() {
            assert!(!super::sweep_no_settle());
        }
        if std::env::var_os("LARP_KEEP_ALL").is_none() {
            assert!(!super::keep_all());
        }
    }
}
