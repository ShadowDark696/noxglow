pub struct Fft {
    size: usize,
    reversed: Vec<usize>,
    cos: Vec<f32>,
    sin: Vec<f32>,
    real: Vec<f32>,
    imaginary: Vec<f32>,
}

impl Fft {
    pub fn new(size: usize) -> Self {
        let effective = size.max(2).next_power_of_two();
        let bits = effective.trailing_zeros() as usize;
        let mut reversed = vec![0usize; effective];
        for (index, slot) in reversed.iter_mut().enumerate() {
            *slot = index.reverse_bits() >> (usize::BITS as usize - bits);
        }
        let half = effective / 2;
        let mut cos = Vec::with_capacity(half);
        let mut sin = Vec::with_capacity(half);
        for index in 0..half {
            let angle = -2.0 * std::f32::consts::PI * index as f32 / effective as f32;
            cos.push(angle.cos());
            sin.push(angle.sin());
        }
        Self {
            size: effective,
            reversed,
            cos,
            sin,
            real: vec![0.0; effective],
            imaginary: vec![0.0; effective],
        }
    }

    pub fn magnitudes(&mut self, input: &[f32], output: &mut [f32]) {
        let size = self.size;
        for index in 0..size {
            let source = self.reversed[index];
            self.real[index] = input.get(source).copied().unwrap_or(0.0);
            self.imaginary[index] = 0.0;
        }
        let mut length = 2;
        while length <= size {
            let half = length / 2;
            let step = size / length;
            for start in (0..size).step_by(length) {
                for offset in 0..half {
                    let table = offset * step;
                    let cos = self.cos[table];
                    let sin = self.sin[table];
                    let even = start + offset;
                    let odd = even + half;
                    let odd_real = self.real[odd] * cos - self.imaginary[odd] * sin;
                    let odd_imaginary = self.real[odd] * sin + self.imaginary[odd] * cos;
                    self.real[odd] = self.real[even] - odd_real;
                    self.imaginary[odd] = self.imaginary[even] - odd_imaginary;
                    self.real[even] += odd_real;
                    self.imaginary[even] += odd_imaginary;
                }
            }
            length *= 2;
        }
        for (index, slot) in output.iter_mut().take(size / 2).enumerate() {
            let real = self.real[index];
            let imaginary = self.imaginary[index];
            *slot = (real * real + imaginary * imaginary).sqrt() / (size as f32 / 2.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_bin_of_sine() {
        let size = 1024;
        let mut fft = Fft::new(size);
        let rate = 48000.0;
        let frequency = 1000.0;
        let input: Vec<f32> = (0..size)
            .map(|index| (2.0 * std::f32::consts::PI * frequency * index as f32 / rate).sin())
            .collect();
        let mut spectrum = vec![0.0; size / 2];
        fft.magnitudes(&input, &mut spectrum);
        let peak = spectrum
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
            .map(|(index, _)| index)
            .unwrap();
        let bin_hz = rate / size as f32;
        assert!((peak as f32 * bin_hz - frequency).abs() < bin_hz * 2.0);
    }

    #[test]
    fn silence_is_zero() {
        let mut fft = Fft::new(512);
        let mut spectrum = vec![0.0; 256];
        fft.magnitudes(&vec![0.0; 512], &mut spectrum);
        assert!(spectrum.iter().all(|value| *value == 0.0));
    }
}
