use crate::command::Command;

pub struct Screen {
    inner: u16,
    display_limit: u16,
}

impl Screen {
    pub fn reset_display(&mut self) {
        self.inner = 0;
    }

    pub fn new() -> Self {
        Self {
            inner: 0,
            display_limit: u16::MAX,
        }
    }

    pub fn new_with_custom_limit(limit: u16) -> Self {
        Self {
            inner: 0,
            display_limit: limit,
        }
    }

    pub fn update_display(&mut self, value: u16) {
        if value > self.display_limit {
        } else {
            self.inner = value;
        }
    }

    pub fn show_display(&self) -> u16 {
        self.inner
    }
    pub fn apply_command(&mut self, instruction: &Command) {
        match instruction {
            Command::Backspace => self.inner /= 10,
            Command::Multiply(value) => {
                if *value > 0 && self.inner <= self.display_limit / value {
                    self.update_display(self.inner * value);
                }
            }
            Command::Divide(value) => self.inner /= value,
            Command::Append(value) => {
                // For part 2
                if self.inner < 1000 {
                    let new = (self.inner * 10) + value;

                    self.update_display(new);
                }
            }
            Command::OctalTransform => {
                let mut n = u32::from(self.inner);
                let mut oct_value = 0_u32;
                let mut place = 1_u32;
                while n > 0 {
                    oct_value += (n % 8) * place;
                    n /= 8;
                    place *= 10;
                }
                if let Ok(val) = u16::try_from(oct_value) {
                    self.update_display(val);
                }
            }
            Command::Replace { old, new } => {
                if old == new {
                    return;
                }
                if self.inner == 0 {
                    if *old == 0 {
                        self.update_display(*new);
                    }
                    return;
                }
                let old_u32 = u32::from(*old);
                let new_u32 = u32::from(*new);
                let mut n = u32::from(self.inner);
                let mut result = 0_u32;
                let mut place = 1_u32;
                while n > 0 {
                    let digit = n % 10;
                    let out_digit = if digit == old_u32 { new_u32 } else { digit };
                    result += out_digit * place;
                    n /= 10;
                    place *= 10;
                }
                if let Ok(val) = u16::try_from(result) {
                    self.update_display(val);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_append_9() {
        // Arrange
        let mut screen = Screen::new();
        let command = Command::Append(4);

        // Act
        screen.apply_command(&command);

        // Assert
        assert_eq!(screen.inner, 4);
    }

    #[test]
    fn test_multiply_4() {
        // Arrange
        let mut screen = Screen::new();
        screen.inner = 2;
        let command = Command::Multiply(4);

        // Act
        screen.apply_command(&command);

        // Assert
        assert_eq!(screen.inner, 8);
    }

    #[test]
    fn test_divide() {
        let mut screen = Screen::new();
        screen.update_display(17);
        let command = Command::Divide(7);

        // Act
        screen.apply_command(&command);

        // Assert
        assert_eq!(screen.inner, 2);
    }

    #[test]
    fn test_replace() {
        // Arrange
        let mut screen = Screen::new();
        screen.update_display(212);
        let command = Command::Replace { old: 2, new: 3 };

        // Act
        screen.apply_command(&command);

        // Assert
        assert_eq!(screen.inner, 313);
    }

    #[test]
    fn test_octal_transform() {
        // Arrange
        let mut screen = Screen::new();
        screen.update_display(137);
        let command = Command::OctalTransform;

        // Act
        screen.apply_command(&command);

        // Assert
        assert_eq!(screen.inner, 211);
    }

    #[test]
    fn test_backspace() {
        // Arrange
        let mut screen = Screen::new();
        screen.update_display(23);
        let command = Command::Backspace;

        // Act
        screen.apply_command(&command);

        // Assert
        assert_eq!(screen.inner, 2);
    }
}
