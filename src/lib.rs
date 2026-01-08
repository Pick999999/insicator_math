// ============================================================
// lib.rs — Pure Rust Technical Indicators Library
// ============================================================

// ------------------------------------------------------------
// Structs
// ------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
pub struct Candle {
    pub time: u64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct ValueAtTime {
    pub time: u64,
    pub value: f64,
}

#[derive(Debug, Clone)]
pub struct EmaAnalysis {
    pub time_candle: u64,
    pub color_candle: String,

    pub ema_short_value: f64,
    pub ema_short_slope_value: f64,
    pub ema_short_slope_direction: String,
    pub is_ema_short_turn_type: String,
    pub short_distance_from_last_turn: usize,
    pub position_short: String,
    pub position_short_desc: String,

    pub ema_long_value: f64,
    pub ema_long_slope_value: f64,
    pub ema_long_slope_direction: String,
    pub is_ema_long_turn_type: String,
    pub long_distance_from_last_turn: usize,
    pub position_long: String,
    pub position_long_desc: String,

    pub is_ema_cut_type: String,
    pub distance_from_cut_point: usize,

    pub previous_color_back1: String,
    pub previous_color_back3: String,

    pub is_ema_short_turn_type_back1: String,
    pub is_ema_short_turn_type_back2: String,
    pub is_ema_short_turn_type_back3: String,
    pub is_ema_short_turn_type_back4: String,

    pub ema_above: String,
    pub ema_above_diff: f64,
}

// ------------------------------------------------------------
// MA Type Enum
// ------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
pub enum MaType {
    EMA,
    HMA,
    WMA,
    SMA,
    EHMA,
}

// ============================================================
// Helper Functions
// ============================================================

fn extract_close(candles: &[Candle]) -> Vec<f64> {
    candles.iter().map(|c| c.close).collect()
}

fn wrap_output(candles: &[Candle], values: Vec<f64>) -> Vec<ValueAtTime> {
    candles
        .iter()
        .zip(values.iter())
        .map(|(c, v)| ValueAtTime {
            time: c.time,
            value: *v,
        })
        .collect()
}

// ============================================================
// Indicators (SMA, EMA, WMA, HMA, EHMA)
// ============================================================

/// Calculate Simple Moving Average
///
/// # Arguments
/// * `candles` - Slice of candle data
/// * `period` - Number of periods for calculation
///
/// # Returns
/// Vector of ValueAtTime containing SMA values
pub fn sma(candles: &[Candle], period: usize) -> Vec<ValueAtTime> {
    let prices = extract_close(candles);
    let mut out = vec![f64::NAN; prices.len()];

    if period == 0 || prices.len() < period {
        return wrap_output(candles, out);
    }

    for i in period - 1..prices.len() {
        let sum: f64 = prices[i - period + 1..=i].iter().sum();
        out[i] = sum / period as f64;
    }

    wrap_output(candles, out)
}

/// Calculate Exponential Moving Average
///
/// # Arguments
/// * `candles` - Slice of candle data
/// * `period` - Number of periods for calculation
///
/// # Returns
/// Vector of ValueAtTime containing EMA values
pub fn ema(candles: &[Candle], period: usize) -> Vec<ValueAtTime> {
    let prices = extract_close(candles);
    let mut out = vec![f64::NAN; prices.len()];

    if period == 0 || prices.is_empty() {
        return wrap_output(candles, out);
    }

    let k = 2.0 / (period as f64 + 1.0);
    let mut prev = prices[0];

    for i in 0..prices.len() {
        if i < period - 1 {
            out[i] = f64::NAN;
        } else if i == period - 1 {
            let sma_val: f64 = prices[0..period].iter().sum::<f64>() / period as f64;
            out[i] = sma_val;
            prev = sma_val;
        } else {
            prev = prices[i] * k + prev * (1.0 - k);
            out[i] = prev;
        }
    }

    wrap_output(candles, out)
}

/// Calculate Weighted Moving Average
///
/// # Arguments
/// * `candles` - Slice of candle data
/// * `period` - Number of periods for calculation
///
/// # Returns
/// Vector of ValueAtTime containing WMA values
pub fn wma(candles: &[Candle], period: usize) -> Vec<ValueAtTime> {
    let prices = extract_close(candles);
    let mut out = vec![f64::NAN; prices.len()];

    if period == 0 || prices.len() < period {
        return wrap_output(candles, out);
    }

    let denom = (period * (period + 1) / 2) as f64;

    for i in period - 1..prices.len() {
        let mut sum = 0.0;
        for j in 0..period {
            sum += prices[i - j] * (period - j) as f64;
        }
        out[i] = sum / denom;
    }

    wrap_output(candles, out)
}

fn wma_values(values: &[f64], period: usize) -> Vec<f64> {
    let mut out = vec![f64::NAN; values.len()];
    if period == 0 || values.len() < period {
        return out;
    }

    let denom = (period * (period + 1) / 2) as f64;

    for i in period - 1..values.len() {
        let mut sum = 0.0;
        for j in 0..period {
            sum += values[i - j] * (period - j) as f64;
        }
        out[i] = sum / denom;
    }

    out
}

/// Calculate Hull Moving Average
///
/// # Arguments
/// * `candles` - Slice of candle data
/// * `period` - Number of periods for calculation
///
/// # Returns
/// Vector of ValueAtTime containing HMA values
pub fn hma(candles: &[Candle], period: usize) -> Vec<ValueAtTime> {
    if period < 2 {
        return wrap_output(candles, vec![f64::NAN; candles.len()]);
    }

    let prices = extract_close(candles);
    let half = period / 2;
    let sqrt_n = (period as f64).sqrt().round() as usize;

    let w1 = wma_values(&prices, half);
    let w2 = wma_values(&prices, period);

    let diff: Vec<f64> = w1.iter().zip(w2.iter()).map(|(a, b)| 2.0 * a - b).collect();
    let h = wma_values(&diff, sqrt_n);

    wrap_output(candles, h)
}

/// Calculate Exponential Hull Moving Average
///
/// # Arguments
/// * `candles` - Slice of candle data
/// * `period` - Number of periods for calculation
///
/// # Returns
/// Vector of ValueAtTime containing EHMA values
pub fn ehma(candles: &[Candle], period: usize) -> Vec<ValueAtTime> {
    let ema_vals: Vec<f64> = ema(candles, period).iter().map(|x| x.value).collect();

    let temp: Vec<Candle> = candles
        .iter()
        .zip(ema_vals.iter())
        .map(|(c, v)| Candle {
            time: c.time,
            open: c.open,
            high: c.high,
            low: c.low,
            close: *v,
        })
        .collect();

    hma(&temp, period)
}

// ============================================================
// MACD
// ============================================================

#[derive(Debug, Clone)]
pub struct MacdResult {
    pub macd: Vec<ValueAtTime>,
    pub signal: Vec<ValueAtTime>,
    pub histogram: Vec<ValueAtTime>,
}

/// Calculate MACD (Moving Average Convergence Divergence)
///
/// # Arguments
/// * `candles` - Slice of candle data
/// * `fast` - Fast EMA period (typically 12)
/// * `slow` - Slow EMA period (typically 26)
/// * `signal_p` - Signal line period (typically 9)
///
/// # Returns
/// MacdResult containing MACD line, signal line, and histogram
pub fn macd(candles: &[Candle], fast: usize, slow: usize, signal_p: usize) -> MacdResult {
    let ema_fast: Vec<f64> = ema(candles, fast).iter().map(|v| v.value).collect();
    let ema_slow: Vec<f64> = ema(candles, slow).iter().map(|v| v.value).collect();

    let macd_line: Vec<f64> = ema_fast
        .iter()
        .zip(ema_slow.iter())
        .map(|(f, s)| f - s)
        .collect();

    let temp: Vec<Candle> = candles
        .iter()
        .zip(macd_line.iter())
        .map(|(c, v)| Candle {
            time: c.time,
            open: c.open,
            high: c.high,
            low: c.low,
            close: *v,
        })
        .collect();

    let signal_line: Vec<f64> = ema(&temp, signal_p).iter().map(|v| v.value).collect();
    let hist: Vec<f64> = macd_line
        .iter()
        .zip(signal_line.iter())
        .map(|(m, s)| m - s)
        .collect();

    MacdResult {
        macd: wrap_output(candles, macd_line),
        signal: wrap_output(candles, signal_line),
        histogram: wrap_output(candles, hist),
    }
}

// ============================================================
// EMA Analysis Helpers
// ============================================================

fn slope(v1: f64, v2: f64) -> f64 {
    v2 - v1
}

fn slope_direction(v: f64) -> &'static str {
    if v > 0.0 {
        "Up"
    } else if v < 0.0 {
        "Down"
    } else {
        "Parallel"
    }
}

fn turn_type(prev: f64, now: f64, next: f64) -> &'static str {
    if prev > now && next > now {
        "TurnUp"
    } else if prev < now && next < now {
        "TurnDown"
    } else {
        "None"
    }
}

fn ema_position(c: &Candle, v: f64) -> &'static str {
    let (body_top, body_bottom) = if c.close >= c.open {
        (c.close, c.open)
    } else {
        (c.open, c.close)
    };

    if v > c.high {
        return "1";
    }

    if v > body_top {
        return "2";
    }

    if v < c.low {
        return "4";
    }

    if v < body_bottom {
        return "3";
    }

    // Inside Body
    let height = body_top - body_bottom;
    if height == 0.0 {
        return "B2";
    }

    let ratio = (v - body_bottom) / height;
    if ratio >= 0.666666666666 {
        "B1"
    } else if ratio >= 0.333333333333 {
        "B2"
    } else {
        "B3"
    }
}

fn get_position_desc(code: &str) -> &'static str {
    match code {
        "1" => "Above High",
        "2" => "Upper Wick",
        "B1" => "Body Top",
        "B2" => "Body Middle",
        "B3" => "Body Bottom",
        "3" => "Lower Wick",
        "4" => "Below Low",
        _ => "Unknown",
    }
}

fn ema_above(short: f64, long: f64) -> &'static str {
    if short > long {
        "ShortAbove"
    } else if short < long {
        "LongAbove"
    } else {
        "Equal"
    }
}

fn back_turn(list: &[&'static str], idx: usize, back: usize) -> &'static str {
    if idx >= back {
        list[idx - back]
    } else {
        "None"
    }
}

// ============================================================
// Main Analysis Logic
// ============================================================

/// Analyze EMA/MA crossovers and patterns
///
/// # Arguments
/// * `candles` - Slice of candle data
/// * `short_p` - Short period for MA
/// * `long_p` - Long period for MA
/// * `short_type` - Type of MA for short period
/// * `long_type` - Type of MA for long period
///
/// # Returns
/// Vector of EmaAnalysis containing detailed analysis for each candle
///
/// # Example
/// ```
/// use your_crate::{Candle, MaType, analyze_ema};
///
/// let candles = vec![
///     Candle { time: 1, open: 100.0, high: 105.0, low: 99.0, close: 103.0 },
///     // ... more candles
/// ];
///
/// let analysis = analyze_ema(&candles, 10, 20, MaType::EMA, MaType::HMA);
/// ```
pub fn analyze_ema(
    candles: &[Candle],
    short_p: usize,
    long_p: usize,
    short_type: MaType,
    long_type: MaType,
) -> Vec<EmaAnalysis> {
    let ema_short = match short_type {
        MaType::EMA => ema(candles, short_p),
        MaType::HMA => hma(candles, short_p),
        MaType::WMA => wma(candles, short_p),
        MaType::SMA => sma(candles, short_p),
        MaType::EHMA => ehma(candles, short_p),
    };

    let ema_long = match long_type {
        MaType::EMA => ema(candles, long_p),
        MaType::HMA => hma(candles, long_p),
        MaType::WMA => wma(candles, long_p),
        MaType::SMA => sma(candles, long_p),
        MaType::EHMA => ehma(candles, long_p),
    };

    let mut out = vec![];

    let mut last_turn_short = 0;
    let mut last_turn_long = 0;
    let mut last_cut = 0;

    let mut short_turn_list = vec!["None"; candles.len()];

    for i in 2..candles.len() - 1 {
        let c = &candles[i];

        // slopes
        let slope_short = slope(ema_short[i - 1].value, ema_short[i].value);
        let slope_long = slope(ema_long[i - 1].value, ema_long[i].value);

        // turn type short
        let turn_s = turn_type(
            ema_short[i - 1].value,
            ema_short[i].value,
            ema_short[i + 1].value,
        );

        short_turn_list[i] = turn_s;

        if turn_s != "None" {
            last_turn_short = i;
        }

        // turn long
        let turn_l = turn_type(
            ema_long[i - 1].value,
            ema_long[i].value,
            ema_long[i + 1].value,
        );

        if turn_l != "None" {
            last_turn_long = i;
        }

        // ema cut
        let cut = if ema_short[i - 1].value < ema_long[i - 1].value
            && ema_short[i].value > ema_long[i].value
        {
            "GoldenCross"
        } else if ema_short[i - 1].value > ema_long[i - 1].value
            && ema_short[i].value < ema_long[i].value
        {
            "DeathCross"
        } else {
            "None"
        };

        if cut != "None" {
            last_cut = i;
        }

        // Color Logic
        let color_candle = if c.close > c.open {
            "Green"
        } else if c.close < c.open {
            "Red"
        } else {
            "Equal"
        };

        let prev_color_1 = if candles[i - 1].close > candles[i - 1].open {
            "Green"
        } else if candles[i - 1].close < candles[i - 1].open {
            "Red"
        } else {
            "Equal"
        };

        let prev_color_3 = if i >= 3 {
            if candles[i - 3].close > candles[i - 3].open {
                "Green"
            } else if candles[i - 3].close < candles[i - 3].open {
                "Red"
            } else {
                "Equal"
            }
        } else {
            "Unknown"
        };

        let pos_short = ema_position(c, ema_short[i].value);
        let pos_long = ema_position(c, ema_long[i].value);

        out.push(EmaAnalysis {
            time_candle: c.time,
            color_candle: color_candle.to_string(),

            ema_short_value: ema_short[i].value,
            ema_short_slope_value: slope_short,
            ema_short_slope_direction: slope_direction(slope_short).to_string(),
            is_ema_short_turn_type: turn_s.to_string(),
            short_distance_from_last_turn: i - last_turn_short,
            position_short: pos_short.to_string(),
            position_short_desc: get_position_desc(pos_short).to_string(),

            ema_long_value: ema_long[i].value,
            ema_long_slope_value: slope_long,
            ema_long_slope_direction: slope_direction(slope_long).to_string(),
            is_ema_long_turn_type: turn_l.to_string(),
            long_distance_from_last_turn: i - last_turn_long,
            position_long: pos_long.to_string(),
            position_long_desc: get_position_desc(pos_long).to_string(),

            is_ema_cut_type: cut.to_string(),
            distance_from_cut_point: i - last_cut,

            previous_color_back1: prev_color_1.to_string(),
            previous_color_back3: prev_color_3.to_string(),

            is_ema_short_turn_type_back1: back_turn(&short_turn_list, i, 1).to_string(),
            is_ema_short_turn_type_back2: back_turn(&short_turn_list, i, 2).to_string(),
            is_ema_short_turn_type_back3: back_turn(&short_turn_list, i, 3).to_string(),
            is_ema_short_turn_type_back4: back_turn(&short_turn_list, i, 4).to_string(),

            ema_above: ema_above(ema_short[i].value, ema_long[i].value).to_string(),
            ema_above_diff: ema_short[i].value - ema_long[i].value,
        });
    }

    out
}

// ============================================================
// Action Logic
// ============================================================

/// Get trading action recommendation based on analysis
///
/// # Arguments
/// * `results` - Slice of EmaAnalysis from analyze_ema
/// * `index` - Index of the candle to check
///
/// # Returns
/// Trading action: "call", "put", "hold", or "none"
pub fn get_action_by_simple(results: &[EmaAnalysis], index: usize) -> &'static str {
    if let Some(analysis) = results.get(index) {
        match analysis.ema_above.as_str() {
            "ShortAbove" => "call",
            "LongAbove" => "put",
            _ => "hold",
        }
    } else {
        "none"
    }
}

// ============================================================
// Tests
// ============================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_candles() -> Vec<Candle> {
        vec![
            Candle {
                time: 1,
                open: 100.0,
                high: 105.0,
                low: 99.0,
                close: 103.0,
            },
            Candle {
                time: 2,
                open: 103.0,
                high: 107.0,
                low: 102.0,
                close: 106.0,
            },
            Candle {
                time: 3,
                open: 106.0,
                high: 108.0,
                low: 104.0,
                close: 105.0,
            },
            Candle {
                time: 4,
                open: 105.0,
                high: 109.0,
                low: 103.0,
                close: 107.0,
            },
            Candle {
                time: 5,
                open: 107.0,
                high: 110.0,
                low: 106.0,
                close: 108.0,
            },
        ]
    }

    #[test]
    fn test_sma() {
        let candles = create_test_candles();
        let result = sma(&candles, 3);
        assert_eq!(result.len(), candles.len());
    }

    #[test]
    fn test_ema() {
        let candles = create_test_candles();
        let result = ema(&candles, 3);
        assert_eq!(result.len(), candles.len());
    }

    #[test]
    fn test_analyze_ema() {
        let candles = create_test_candles();
        let result = analyze_ema(&candles, 2, 3, MaType::EMA, MaType::SMA);
        assert!(!result.is_empty());
    }
}
