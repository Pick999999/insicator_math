// =====================================================================
//  lib.rs — Rust Indicators Library (SAFE MODE 100% - No Panic Ever)
// =====================================================================

use std::panic::catch_unwind;

// ------------------------------------------------------------
// Safe Math Helpers (ป้องกัน overflow, index error, divide-by-zero)
// ------------------------------------------------------------
fn safe_sub(a: u64, b: u64) -> u64 {
    a.saturating_sub(b) // ไม่ panic
}

fn safe_div(a: f64, b: f64) -> f64 {
    if b == 0.0 { f64::NAN } else { a / b }
}

fn safe_get(v: &[f64], i: usize) -> f64 {
    if i >= v.len() { f64::NAN } else { v[i] }
}

fn safe_idx<T: Copy>(v: &[T], i: usize) -> Option<T> {
    v.get(i).copied()
}

// ------------------------------------------------------------
// Candle + ValueAtTime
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

// ------------------------------------------------------------
// Utils
// ------------------------------------------------------------
fn extract_close(candles: &[Candle]) -> Vec<f64> {
    candles.iter().map(|c| c.close).collect()
}

fn wrap_output(candles: &[Candle], values: Vec<f64>) -> Vec<ValueAtTime> {
    candles.iter()
        .zip(values.iter())
        .map(|(c, v)| ValueAtTime { time: c.time, value: *v })
        .collect()
}

// ------------------------------------------------------------
// SAFE SMA
// ------------------------------------------------------------
pub fn sma(candles: &[Candle], period: usize) -> Vec<ValueAtTime> {
    catch_unwind(|| sma_inner(candles, period))
        .unwrap_or_else(|_| wrap_output(candles, vec![f64::NAN; candles.len()]))
}

fn sma_inner(candles: &[Candle], period: usize) -> Vec<ValueAtTime> {
    let prices = extract_close(candles);
    let mut out = vec![f64::NAN; prices.len()];

    if period == 0 || prices.len() < period {
        return wrap_output(candles, out);
    }

    for i in period - 1..prices.len() {
        let mut sum = 0.0;
        for j in 0..period {
            sum += safe_get(&prices, i - j);
        }
        out[i] = safe_div(sum, period as f64);
    }

    wrap_output(candles, out)
}

// ------------------------------------------------------------
// SAFE EMA
// ------------------------------------------------------------
pub fn ema(candles: &[Candle], period: usize) -> Vec<ValueAtTime> {
    catch_unwind(|| ema_inner(candles, period))
        .unwrap_or_else(|_| wrap_output(candles, vec![f64::NAN; candles.len()]))
}

fn ema_inner(candles: &[Candle], period: usize) -> Vec<ValueAtTime> {
    let prices = extract_close(candles);
    let mut out = vec![f64::NAN; prices.len()];
    if period == 0 || prices.is_empty() { return wrap_output(candles, out); }

    let k = 2.0 / (period as f64 + 1.0);
    let mut prev = prices[0];

    for i in 0..prices.len() {
        if i < period - 1 {
            out[i] = f64::NAN;
        } else if i == period - 1 {
            let mut sum = 0.0;
            for j in 0..period {
                sum += prices[j];
            }
            let sma_val = sum / period as f64;
            out[i] = sma_val;
            prev = sma_val;
        } else {
            let close = safe_get(&prices, i);
            prev = close * k + prev * (1.0 - k);
            out[i] = prev;
        }
    }

    wrap_output(candles, out)
}

// ------------------------------------------------------------
// SAFE WMA
// ------------------------------------------------------------
pub fn wma(candles: &[Candle], period: usize) -> Vec<ValueAtTime> {
    catch_unwind(|| wma_inner(candles, period))
        .unwrap_or_else(|_| wrap_output(candles, vec![f64::NAN; candles.len()]))
}

fn wma_inner(candles: &[Candle], period: usize) -> Vec<ValueAtTime> {
    let prices = extract_close(candles);
    let mut out = vec![f64::NAN; prices.len()];

    if period == 0 || prices.len() < period {
        return wrap_output(candles, out);
    }

    let denom = (period * (period + 1) / 2) as f64;

    for i in period - 1..prices.len() {
        let mut sum = 0.0;
        for j in 0..period {
            sum += safe_get(&prices, i - j) * (period - j) as f64;
        }
        out[i] = safe_div(sum, denom);
    }

    wrap_output(candles, out)
}

// ------------------------------------------------------------
// SAFE HMA
// ------------------------------------------------------------
pub fn hma(candles: &[Candle], period: usize) -> Vec<ValueAtTime> {
    catch_unwind(|| hma_inner(candles, period))
        .unwrap_or_else(|_| wrap_output(candles, vec![f64::NAN; candles.len()]))
}

fn hma_inner(candles: &[Candle], period: usize) -> Vec<ValueAtTime> {
    if period < 2 {
        return wrap_output(candles, vec![f64::NAN; candles.len()]);
    }

    let prices = extract_close(candles);
    let half = period / 2;
    let sqrt_n = (period as f64).sqrt() as usize;

    let w1 = wma_values(&prices, half);
    let w2 = wma_values(&prices, period);

    let diff: Vec<f64> = w1.iter().zip(w2.iter())
        .map(|(a, b)| 2.0 * a - b)
        .collect();

    let h = wma_values(&diff, sqrt_n);

    wrap_output(candles, h)
}

fn wma_values(values: &[f64], period: usize) -> Vec<f64> {
    let mut out = vec![f64::NAN; values.len()];
    if period == 0 || values.len() < period { return out; }

    let denom = (period * (period + 1) / 2) as f64;

    for i in period - 1..values.len() {
        let mut sum = 0.0;
        for j in 0..period {
            sum += safe_get(values, i - j) * (period - j) as f64;
        }
        out[i] = safe_div(sum, denom);
    }
    out
}

// ------------------------------------------------------------
// SAFE EHMA
// ------------------------------------------------------------
pub fn ehma(candles: &[Candle], period: usize) -> Vec<ValueAtTime> {
    catch_unwind(|| ehma_inner(candles, period))
        .unwrap_or_else(|_| wrap_output(candles, vec![f64::NAN; candles.len()]))
}

fn ehma_inner(candles: &[Candle], period: usize) -> Vec<ValueAtTime> {
    let ema_vals: Vec<f64> = ema(candles, period).iter().map(|v| v.value).collect();

    let temp_candles: Vec<Candle> = candles.iter().zip(ema_vals.iter()).map(|(c, v)| Candle {
        time: c.time,
        open: c.open,
        high: c.high,
        low: c.low,
        close: *v,
    }).collect();

    hma(&temp_candles, period)
}

// ------------------------------------------------------------
// SAFE MACD
// ------------------------------------------------------------
pub struct MacdResult {
    pub macd: Vec<ValueAtTime>,
    pub signal: Vec<ValueAtTime>,
    pub histogram: Vec<ValueAtTime>,
}

pub fn macd(candles: &[Candle], fast: usize, slow: usize, signal_p: usize) -> MacdResult {
    catch_unwind(|| macd_inner(candles, fast, slow, signal_p))
        .unwrap_or_else(|_| MacdResult {
            macd: wrap_output(candles, vec![f64::NAN; candles.len()]),
            signal: wrap_output(candles, vec![f64::NAN; candles.len()]),
            histogram: wrap_output(candles, vec![f64::NAN; candles.len()]),
        })
}

fn macd_inner(candles: &[Candle], fast: usize, slow: usize, signal_p: usize) -> MacdResult {
    let ema_fast: Vec<f64> = ema(candles, fast).iter().map(|v| v.value).collect();
    let ema_slow: Vec<f64> = ema(candles, slow).iter().map(|v| v.value).collect();

    let macd_line: Vec<f64> = ema_fast.iter().zip(ema_slow.iter())
        .map(|(f, s)| f - s)
        .collect();

    let temp_candles: Vec<Candle> = candles.iter().zip(macd_line.iter()).map(|(c, v)| Candle {
        time: c.time,
        open: c.open,
        high: c.high,
        low: c.low,
        close: *v,
    }).collect();

    let signal_line: Vec<f64> = ema(&temp_candles, signal_p).iter().map(|v| v.value).collect();
    let hist: Vec<f64> = macd_line.iter().zip(signal_line.iter()).map(|(m, s)| m - s).collect();

    MacdResult {
        macd: wrap_output(candles, macd_line),
        signal: wrap_output(candles, signal_line),
        histogram: wrap_output(candles, hist),
    }
}
