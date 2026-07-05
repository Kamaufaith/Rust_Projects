use std::fmt;

#[derive(Debug)]
struct Cargo {
    id: u32,
    weight:f64,
    destination: String,
}

impl fmt::Display for Cargo {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "#id:{:04}, weight:{:.2}kg, destination:{}", self.id, self.weight, self.destination.to_uppercase())
    }
}

fn main() {
    let cargo = Cargo{id:42, weight:1250.5, destination:String::from("Tokyo")};
    println!("Display: {}", cargo);
    println!("Debug: {:?}", cargo);
}
