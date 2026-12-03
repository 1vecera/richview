//! Preflight for the temporary row-backed Wasm path. The 500k calendar profile used
//! about 7.7 kB of peak linear memory per row. Round up and reserve 128 MiB of
//! wasm32 address space outside this workspace estimate.

pub(crate) const BYTES_PER_ROW: u64 = 8 * 1024;
pub(crate) const BUDGET: u64 = (1 << 32) - (128 << 20);
pub(crate) const MAX_ROWS: u64 = BUDGET / BYTES_PER_ROW;

pub(crate) fn over_budget(rows: usize) -> Option<u64> {
    let estimated = (rows as u64).saturating_mul(BYTES_PER_ROW);
    (estimated > BUDGET).then_some(estimated)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_the_estimated_row_workspace_limit() {
        assert_eq!(over_budget(500_000), None);
        assert_eq!(over_budget(MAX_ROWS as usize), None);
        assert_eq!(
            over_budget(MAX_ROWS as usize + 1),
            Some((MAX_ROWS + 1) * BYTES_PER_ROW)
        );
        assert_eq!(over_budget(1_000_000), Some(1_000_000 * BYTES_PER_ROW));
    }
}
