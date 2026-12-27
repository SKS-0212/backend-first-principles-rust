#[derive(Debug)]
pub struct Age(u8);

impl Age {
    pub fn year(&self) -> u8 {
        self.0
    }
}

impl TryFrom<i64> for Age {
    type Error = &'static str;

    fn try_from(value: i64) -> Result<Self, Self::Error> {
        if !(0..=150).contains(&value) {
            return Err("age must be 0 to 150");
        }
        Ok(Age(value as u8))
    }
}

fn print_ticket(age: Age) {
    println!("ticket for a {}-year-old", age.year());
}

fn main() {
    let good: Result<Age, &'static str> = Age::try_from(30);
    let bad: Result<Age, &'static str> = Age::try_from(-5);

    println!("{good:?}");
    println!("{bad:?}");

    if let Ok(age) = good {
        print_ticket(age);
    }
}
