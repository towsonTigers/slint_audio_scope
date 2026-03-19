pub struct Renderer {
    width: usize,
    height: usize,
}

impl Renderer {
    pub async fn new(w: usize, h: usize) -> Self {
        Self { width: w, height: h }
    }

    pub fn render_waveform(&mut self, samples: &[f32]) -> Vec<u8> {
        let mut frame = vec![0u8; self.width * self.height * 4];

        let mid = self.height as f32 / 2.0;
        let step = samples.len().max(1) as f32 / self.width as f32;

        for x in 0..self.width {
            let idx = (x as f32 * step) as usize;
            let v = samples.get(idx).copied().unwrap_or(0.0);

            let y = (mid - v * mid) as i32;

            if y >= 0 && y < self.height as i32 {
                let i = (y as usize * self.width + x) * 4;

                frame[i] = 0;
                frame[i + 1] = 255;
                frame[i + 2] = 200;
                frame[i + 3] = 255;
            }
        }

        frame
    }
}