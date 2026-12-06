#[derive(PartialEq,Debug)]
pub enum Command {
    Append(u16),
    Multiply(u16),
    Divide(u16), // Refers to integer division
    Replace { old: u16, new: u16 },
    OctalTransform,
    Backspace,
}

fn convert_char_to_u16(c: char) -> Result<u16, ()> {
    match c {
        '0' => Ok(0),
        '1' => Ok(1),
        '2' => Ok(2),
        '3' => Ok(3),
        '4' => Ok(4),
        '5' => Ok(5),
        '6' => Ok(6),
        '7' => Ok(7),
        '8' => Ok(8),
        '9' => Ok(9),
        _ => Err(())
    }
}

impl TryFrom<&str> for Command {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let stuff: Vec<char> = value.chars().collect();
        match stuff.len() {
            3 => {
                if let Ok(value) = convert_char_to_u16(stuff[1]) {
                    Ok(Command::Append(value))
                } else {
                    Err(format!(
                        "Unable to parse number to append, raw command: {}",
                        value
                    ))
                }
            }
            4 => {
                if stuff[1] == '*' {
                    if let Ok(value) = convert_char_to_u16(stuff[2]) {
                        Ok(Command::Multiply(value))
                    } else {
                        Err(format!(
                            "Unable to parse number to multiply. Raw command: {}",
                            value
                        ))
                    }
                } else if stuff[1] == '/' {
                    if let Ok(value) = convert_char_to_u16(stuff[2]) {
                        Ok(Command::Divide(value))
                    } else {
                        Err(format!(
                            "Unable to parse number to divide. Raw command: {}",
                            value
                        ))
                    }
                } else {
                    Err(format!(
                        "Unable to parse command, expected * or /. Raw command: {}",
                        value
                    ))
                }
            }
            5 => {
                if stuff[1] =='o' &&  stuff[2] == 'c' && stuff[3] == 't' {
                    Ok(Command::OctalTransform)
                } else {
                    Err(format!(
                        "Unable to parse command, expected [oct] but found [{}]",
                        value
                    ))
                }
            }
            6 => {
                if stuff[1..=4] == ['b', 'k', 's', 'p'] {
                    Ok(Command::Backspace)
                } else if stuff[2..=3] == ['-', '>'] {
                    if let Ok(left) = convert_char_to_u16(stuff[1]) {
                        if let Ok(right) = convert_char_to_u16(stuff[4]) {
                            Ok(Command::Replace {
                                old: left,
                                new: right,
                            })
                        } else {
                            Err(format!(
                                "Unable to parse replacement number. raw command: {}",
                                value
                            ))
                        }
                    } else {
                        Err(format!(
                            "Unable to parse number to replace. Raw command: {}",
                            value
                        ))
                    }
                } else {
                    Err(format!(
                        "Unable to parse command expected bksp or replace command but found {}",
                        value
                    ))
                }
            }
            _ => Err(format!("Unrecognized comand: {}", value)),
        }
    }
}

impl std::fmt::Display for Command {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Command::Backspace => write!(f, "[bksp]"),
            Command::OctalTransform => write!(f, "[oct]"),
            Command::Multiply(value) => write!(f, "[*{}]", value),
            Command::Divide(value) => write!(f, "[/{}]", value),
            Command::Append(value) => write!(f, "[{}]", value),
            Command::Replace { old, new } => write!(f, "[{}->{}]", old, new),
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_just_append() {
        // Arrange
        let input = "[7]";

        // Act
        let attempt = Command::try_from(input);

        // Assert
        assert!(attempt.unwrap() == Command::Append(7));
    }
}
