pub fn ema(values: &[f64], period: usize) -> Vec<f64> {
    let mut result = Vec::new();
    if values.is_empty() || period == 0 {
        return result;
    }

    let k = 2.0 / (period as f64 + 1.0);
    let mut ema_prev = values[0];

    for (i, &price) in values.iter().enumerate() {
        if i == 0 {
            ema_prev = price;
            result.push(ema_prev);
        } else {
            let ema_now = price * k + ema_prev * (1.0 - k);
            ema_prev = ema_now;
            result.push(ema_now);
        }
    }
    result
}

pub fn wma(values: &[f64], period: usize) -> Vec<f64> {
    let mut result = Vec::new();
    if period == 0 || values.len() < period {
        return result;
    }

    for i in 0..=values.len() - period {
        let slice = &values[i..i + period];
        let mut numerator = 0.0;
        let mut denominator = 0.0;

        for j in 0..period {
            numerator += (j as f64 + 1.0) * slice[j];
            denominator += (j as f64 + 1.0);
        }

        result.push(numerator / denominator);
    }
    result
}

pub fn hma(values: &[f64], period: usize) -> Vec<f64> {
    if period < 2 {
        return vec![];
    }

    let half = (period as f64 / 2.0).round() as usize;
    let sqrt_p = (period as f64).sqrt().round() as usize;

    let wma1 = wma(values, half);
    let wma2 = wma(values, period);

    // WMA(2*WMA(half) - WMA(period), sqrt(period))
    let mut diff = Vec::new();
    for i in 0..wma2.len() {
        diff.push(2.0 * wma1[i] - wma2[i]);
    }

    wma(&diff, sqrt_p)
}

pub fn ehma(values: &[f64], period: usize) -> Vec<f64> {
    // Extended Hull MA = EMA( HMA(period), sqrt(period) )
    let sqrt_p = (period as f64).sqrt().round() as usize;
    let h = hma(values, period);
    ema(&h, sqrt_p)
}

pub fn thma(values: &[f64], period: usize) -> Vec<f64> {
    // Triple Hull MA (custom)
    let h1 = hma(values, period);
    let h2 = hma(&h1, period);
    hma(&h2, period)
}
