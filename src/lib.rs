// ============================================================
//  Rust Indicator + EMA Analysis Library  (Single File lib.rs)
// ============================================================

// ---------------------------------------------
// Struct หลัก
// ---------------------------------------------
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

// ---------------------------------------------
// Extract & Wrap Utilities
// ---------------------------------------------
fn extract_close(candles: &[Candle]) -> Vec<f64> {
    candles.iter().map(|c| c.close).collect()
}

fn wrap_output(candles: &[Candle], values: Vec<f64>) -> Vec<ValueAtTime> {
    candles.iter().zip(values.iter()).map(|(c, v)| ValueAtTime { time: c.time, value: *v }).collect()
}

// ============================================================
//                 INDICATORS (SMA, EMA, HMA, MACD)
// ============================================================

// -------------------- SMA --------------------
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

// -------------------- EMA --------------------
pub fn ema(candles: &[Candle], period: usize) -> Vec<ValueAtTime> {
    let prices = extract_close(candles);
    let mut out = vec![f64::NAN; prices.len()];
    if period == 0 || prices.is_empty() { return wrap_output(candles, out); }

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

// -------------------- WMA Helper --------------------
fn wma_values(values: &[f64], period: usize) -> Vec<f64> {
    let mut out = vec![f64::NAN; values.len()];
    if period == 0 || values.len() < period { return out; }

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

// -------------------- WMA --------------------
pub fn wma(candles: &[Candle], period: usize) -> Vec<ValueAtTime> {
    wrap_output(candles, wma_values(&extract_close(candles), period))
}

// -------------------- HMA --------------------
pub fn hma(candles: &[Candle], period: usize) -> Vec<ValueAtTime> {
    if period < 2 { return wrap_output(candles, vec![f64::NAN; candles.len()]); }

    let prices = extract_close(candles);
    let half = period / 2;
    let sqrt_n = (period as f64).sqrt().round() as usize;

    let w1 = wma_values(&prices, half);
    let w2 = wma_values(&prices, period);

    let diff: Vec<f64> = w1.iter().zip(w2.iter()).map(|(a, b)| 2.0 * a - b).collect();

    wrap_output(candles, wma_values(&diff, sqrt_n))
}

// -------------------- EHMA --------------------
pub fn ehma(candles: &[Candle], period: usize) -> Vec<ValueAtTime> {
    let ema_vals: Vec<f64> = ema(candles, period).iter().map(|v| v.value).collect();

    let temp: Vec<Candle> = candles.iter().zip(ema_vals.iter()).map(|(c, v)| Candle {
        time: c.time, open: c.open, high: c.high, low: c.low, close: *v
    }).collect();

    hma(&temp, period)
}

// ============================================================
// MACD
// ============================================================
pub struct MacdResult {
    pub macd: Vec<ValueAtTime>,
    pub signal: Vec<ValueAtTime>,
    pub histogram: Vec<ValueAtTime>,
}

pub fn macd(candles: &[Candle], fast: usize, slow: usize, signal_p: usize) -> MacdResult {
    let ema_fast: Vec<f64> = ema(candles, fast).iter().map(|v| v.value).collect();
    let ema_slow: Vec<f64> = ema(candles, slow).iter().map(|v| v.value).collect();

    let macd_line: Vec<f64> = ema_fast.iter().zip(ema_slow.iter()).map(|(f, s)| f - s).collect();

    let temp: Vec<Candle> = candles.iter().zip(macd_line.iter()).map(|(c, v)| Candle {
        time: c.time, open: c.open, high: c.high, low: c.low, close: *v
    }).collect();

    let signal_line: Vec<f64> = ema(&temp, signal_p).iter().map(|v| v.value).collect();

    let hist: Vec<f64> = macd_line.iter().zip(signal_line.iter()).map(|(m, s)| m - s).collect();

    MacdResult {
        macd: wrap_output(candles, macd_line),
        signal: wrap_output(candles, signal_line),
        histogram: wrap_output(candles, hist),
    }
}

// ============================================================
//   EMA Analysis Struct & Function (รวมตามที่สั่ง)
// ============================================================

#[derive(Debug, Clone)]
pub struct EmaAnalysis {
    pub time_candle: u64,
    pub color_candle: &'static str,

    pub ema_short_value: f64,
    pub ema_short_slope_value: f64,
    pub ema_short_slope_direction: &'static str,
    pub is_ema_short_turn_type: &'static str,
    pub short_distance_from_last_turn: usize,
    pub position_short: &'static str,

    pub ema_long_value: f64,
    pub ema_long_slope_value: f64,
    pub ema_long_slope_direction: &'static str,
    pub is_ema_long_turn_type: &'static str,
    pub long_distance_from_last_turn: usize,
    pub position_long: &'static str,

    pub is_ema_cut_type: &'static str,
    pub distance_from_cut_point: usize,

    pub previous_color_back1: &'static str,
    pub previous_color_back2: &'static str,
}

// ---------------------------------------------
// Helper Functions
// ---------------------------------------------
fn candle_color(c: &Candle) -> &'static str {
    if c.close > c.open { "Green" }
    else if c.close < c.open { "Red" }
    else { "Equal" }
}

fn slope(a: f64, b: f64) -> f64 {
    b - a
}

fn slope_dir(v: f64) -> &'static str {
    if v > 0.0 { "Up" }
    else if v < 0.0 { "Down" }
    else { "Parallel" }
}

fn turn_type(prev: f64, curr: f64, next: f64) -> &'static str {
    if curr > prev && curr > next { "TurnDown" }
    else if curr < prev && curr < next { "TurnUp" }
    else { "None" }
}

fn position(ema: f64, candle: &Candle) -> &'static str {
    if ema > candle.high { "Above" }
    else if ema < candle.low { "Below" }
    else { "Inside" }
}

fn cut_type(short_prev: f64, short_curr: f64, long_prev: f64, long_curr: f64) -> &'static str {
    if short_prev < long_prev && short_curr > long_curr { "GoldenCross" }
    else if short_prev > long_prev && short_curr < long_curr { "DeathCross" }
    else { "None" }
}

// ============================================================
//  ฟังก์ชันวิเคราะห์ EMA แบบรวม (Short + Long)
// ============================================================
pub fn analyze_ema(candles: &[Candle], ema_short: &[ValueAtTime], ema_long: &[ValueAtTime]) 
    -> Vec<EmaAnalysis> 
{
    let mut out = vec![];

    let mut last_turn_short = 0usize;
    let mut last_turn_long = 0usize;
    let mut last_cut = 0usize;

    for i in 2..candles.len() {
        let c = &candles[i];

        // slope
        let ss = slope(ema_short[i - 1].value, ema_short[i].value);
        let ls = slope(ema_long[i - 1].value, ema_long[i].value);

        // turn
        let turn_s = turn_type(ema_short[i - 1].value, ema_short[i].value, ema_short[i + 1 - 1].value);
        if turn_s != "None" { last_turn_short = i; }

        let turn_l = turn_type(ema_long[i - 1].value, ema_long[i].value, ema_long[i + 1 - 1].value);
        if turn_l != "None" { last_turn_long = i; }

        // cross
        let c_type = cut_type(
            ema_short[i - 1].value, ema_short[i].value,
            ema_long[i - 1].value, ema_long[i].value
        );
        if c_type != "None" { last_cut = i; }

        out.push(EmaAnalysis {
            time_candle: c.time,
            color_candle: candle_color(c),

            ema_short_value: ema_short[i].value,
            ema_short_slope_value: ss,
            ema_short_slope_direction: slope_dir(ss),
            is_ema_short_turn_type: turn_s,
            short_distance_from_last_turn: i - last_turn_short,
            position_short: position(ema_short[i].value, c),

            ema_long_value: ema_long[i].value,
            ema_long_slope_value: ls,
            ema_long_slope_direction: slope_dir(ls),
            is_ema_long_turn_type: turn_l,
            long_distance_from_last_turn: i - last_turn_long,
            position_long: position(ema_long[i].value, c),

            is_ema_cut_type: c_type,
            distance_from_cut_point: i - last_cut,

            previous_color_back1: candle_color(&candles[i - 1]),
            previous_color_back2: candle_color(&candles[i - 2]),
        });
    }

    out
}
