use rand::Rng;

const CHARSET: &[char] = &['0', '1', 'F', 'e', 'O', '2'];
pub struct Stream {
    pub x: u16,
    pub y: f32,
    pub speed: f32,
    pub len: u16,
    pub char: Vec<char>
}

impl Stream {
    pub fn new(x: u16, height: u16) -> Self {
        let mut rng = rand::rng();
        let len = rng.random_range(5..height / 2);
        let mut chars = Vec::new();

        for _ in 0..len {
            chars.push(CHARSET[rng.random_range(0..CHARSET.len())]);
        }

        Self {
            x,
            y: rng.random_range(0..height) as f32 * -1.0,
            speed: rng.random_range(0.2..0.8),
            len,
            char: chars
        }
    }

    pub fn update(&mut self, height: u16) {
        self.y += self.speed;

        // Randomly change characters in the stream to give it that "glitch" effect
        let mut rng = rand::rng();
        if rng.random_bool(0.05) {
            let idx = rng.random_range(0..self.char.len());
            self.char[idx] = CHARSET[rng.random_range(0..CHARSET.len())];
        }

        // Reset if it falls off the screen
        if self.y as u16 > height + self.len {
            self.y = 0.0;
            self.speed = rng.random_range(0.2..0.8);
        }
    }
}