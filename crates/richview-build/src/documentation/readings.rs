//! The readings behind the half-million-points demo: one greenhouse sensor, one reading a minute.
//!
//! The series is generated, not measured. Every build writes the same bytes, because the series
//! uses integer arithmetic and a fixed seed only: no clock, no floating point and no host library.
//! The demo page says so plainly. The file holds one little-endian `i16` per reading, in tenths of
//! a degree Celsius, which the page turns into numbers at the precision the series has.

/// Readings in the full demo: one a minute for a little under a year.
pub(super) const COUNT: usize = 500_000;
/// Readings a phone loads: the first of the same series.
pub(super) const PHONE_COUNT: usize = 100_000;
// A phone's set is the start of the full one, never more of it.
const _: () = assert!(PHONE_COUNT < COUNT);
/// The first reading's time, 2026-01-01T00:00:00Z, in milliseconds since the Unix epoch.
pub(super) const START_MS: i64 = 1_767_225_600_000;
/// The time between two readings.
pub(super) const STEP_MS: i64 = 60_000;

/// Minutes in the year the seasonal swing follows.
const YEAR_MINUTES: u64 = 525_600;
const DAY_MINUTES: u64 = 1_440;
const SEED: u64 = 0x2026_1204_0A39_DA0D;
/// A full turn of the integer sine.
const TURN: u32 = 65_536;

struct Random(u64);

impl Random {
    /// xorshift64*, so the same seed gives the same numbers on every host.
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// A whole number from `low` to `high`, both included.
    fn between(&mut self, low: i64, high: i64) -> i64 {
        low + (self.next() >> 33) as i64 % (high - low + 1)
    }
}

/// A sine of a turn counted in 1/65,536ths, scaled to -1,000..=1,000, from two parabolas that
/// meet smoothly at the zero crossings.
fn swing(turn: u32) -> i64 {
    let half = i64::from(TURN / 2);
    let at = i64::from(turn % TURN);
    let (at, sign) = if at < half { (at, 1) } else { (at - half, -1) };
    sign * 4_000 * at * (half - at) / (half * half)
}

/// The negative cosine of a turn: lowest at zero, highest at half a turn.
fn lift(turn: u64) -> i64 {
    swing(((turn + u64::from(TURN) * 3 / 4) % u64::from(TURN)) as u32)
}

/// The series in tenths of a degree Celsius: a seasonal swing, a daily cycle, slow weather, sensor
/// jitter and now and then a vent opening that cools the greenhouse for a while.
pub(super) fn series() -> Vec<i16> {
    let mut random = Random(SEED);
    let mut weather: i64 = 0;
    let mut vent_left: i64 = 0;
    let mut vent_depth: i64 = 0;
    let mut vent_length: i64 = 1;
    let mut out = Vec::with_capacity(COUNT);
    for minute in 0..COUNT as u64 {
        // Lowest at the start of January and highest at midsummer.
        let season = 75 * lift(minute * u64::from(TURN) / YEAR_MINUTES) / 1_000;
        // Lowest at 04:00 and highest at 16:00.
        let clock = (minute + DAY_MINUTES - 240) % DAY_MINUTES;
        let day = 35 * lift(clock * u64::from(TURN) / DAY_MINUTES) / 1_000;
        // A random walk that is pulled back to zero over about a day and a half. Sixty-fourths of
        // a tenth keep the small steps from rounding away.
        weather += random.between(-28, 28) - weather / 2_048;
        let jitter = random.between(-1, 1);
        if vent_left == 0 && random.between(0, 5_999) == 0 {
            vent_length = random.between(15, 59);
            vent_left = vent_length;
            vent_depth = random.between(25, 59);
        }
        let vent = if vent_left > 0 {
            vent_left -= 1;
            // The cooling eases off as the vent closes.
            vent_depth * (vent_left + 1) / vent_length
        } else {
            0
        };
        let tenths = 160 + season + day + weather / 64 + jitter - vent;
        out.push(tenths as i16);
    }
    out
}

/// The file the page loads: the series as little-endian `i16`.
pub(super) fn bytes() -> Vec<u8> {
    series()
        .iter()
        .flat_map(|tenths| tenths.to_le_bytes())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fnv1a(bytes: &[u8]) -> u64 {
        bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
            (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
        })
    }

    #[test]
    fn the_series_has_the_same_bytes_on_every_build() {
        let first = bytes();
        assert_eq!(first, bytes());
        assert_eq!(first.len(), COUNT * 2);
        // A change to the generator changes the page's data; update this hash on purpose.
        assert_eq!(fnv1a(&first), 0xe2e2_b49f_eb70_8aaf, "the series changed");
    }

    #[test]
    fn the_series_reads_like_a_greenhouse() {
        let tenths = series();
        let (low, high) = (*tenths.iter().min().unwrap(), *tenths.iter().max().unwrap());
        assert!((-150..0).contains(&low), "lowest {low}");
        assert!((260..400).contains(&high), "highest {high}");
        // Summer is warmer than winter, and the afternoon than the night, on average.
        let mean = |range: std::ops::Range<usize>| {
            range.clone().map(|at| i64::from(tenths[at])).sum::<i64>() / range.len() as i64
        };
        assert!(mean(250_000..260_000) > mean(0..10_000) + 80);
        let at = |hour: usize| {
            (0..COUNT / 1_440)
                .map(|day| i64::from(tenths[day * 1_440 + hour * 60]))
                .sum::<i64>()
        };
        assert!(at(16) > at(4));
    }

    #[test]
    fn the_series_spans_the_dates_the_page_names() {
        // 500,000 one-minute readings from 1 January 2026 end at 05:19 on 14 December.
        let last = START_MS + (COUNT as i64 - 1) * STEP_MS;
        assert_eq!(last, 1_797_225_540_000);
        // The first 100,000 end at 10:39 on 11 March.
        assert_eq!(
            START_MS + (PHONE_COUNT as i64 - 1) * STEP_MS,
            1_773_225_540_000
        );
    }

    #[test]
    fn the_integer_sine_is_a_sine() {
        assert_eq!(swing(0), 0);
        assert_eq!(swing(TURN / 4), 1_000);
        assert_eq!(swing(TURN / 2), 0);
        assert_eq!(swing(TURN * 3 / 4), -1_000);
        assert_eq!(lift(0), -1_000);
        assert_eq!(lift(u64::from(TURN) / 2), 1_000);
    }
}
