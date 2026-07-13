// Rust is all about guaranteed safety

fn main() {
    // Ownership vs clone vs reference
    // let s1 = String::from("photon");
    // let s2 = s1.clone(); -- separate variable with own instance of value (responsible for gc)
    // let s2 = &s1; -- separate variable with viewing rights
    // println!("{}", s1);
    // println!("{}", s2);

    // Mutable references
    // let mut count = 0; // variables are immut by default
    // // let r1 = &count -- only 1 mut or many immut (if immut is halfway reading, mut wil cause bad data)
    // let r2 = &mut count; // creates mutable reference (read&write)
    // *r2 += 1; // the * "dereferences" r, "go to the value r points at and change it"
    // // * is needed to reach through the reference
    // print!("{}", count);

    // Options - value or nothing (Some is required to use the value)
    // let numbers = vec![1, 2, 3];
    // let fourth = numbers.get(3);

    // match fourth { // match requires all bases covered
    //     Some(value) => println!("Found: {}", value),
    //     None => println!("Nothing there"),
    // }

    // The core reason for Some is to force Rust to check its existence (max strict/safety)
    // let result = max_kinetic_energy(6.0e14, 3.0e-19);
    // match result { // match is used to convert an option into a number that can be used
    //     Some(energy) => println!("Electron ejected with energy: {}", energy),
    //     None => println!("No ejection - insufficient energy"), // None ensures
    // }
    // This ensures a value has 0 chance of being used as a value when it should not
    // ^ esp when values change and are random

    // Results - success of value or failure + explanation
    // let result1 = "42".parse::<i32>();
    // let result2 = "not a number".parse::<i32>();
    // println!("{:?}", result1);
    // println!("{:?}", result2); // parses (any function) can fail

    // match result1 {
    //     Ok(value) => println!("Parsed: {}", value),
    //     Err(e) => println!("Failed to parse: {}", e), // same template as Option
    // }
    // Err case isnt compile error or crash, system expects it and continues

    // Structs
    let p = Photon {
        frequency: 6.0e14,
        intensity: 1.0,
    };

    println!("Frequency: {}", p.frequency);
    println!("Energy: {}", p.energy());
    println!("Description: {}", p.describe());
}

// Option<f64> : number or nothing at all
// f64 is always a real number, no possibility of null (if absency risked then use option which gives Some/None)
fn max_kinetic_energy(frequency: f64, work_function: f64) -> Option<f64> {
    const PLANCK: f64 = 6.626e-34;
    let photon_energy = PLANCK * frequency;

    if photon_energy > work_function {
        Some(photon_energy - work_function)
    } else {
        None
    }
}

struct Photon { // for properties
    frequency: f64,
    intensity: f64,
}

// a type can have different impl blocks (shared, reusable "contract" of behaviour and for others to implement)
impl Photon { // for functions
    fn energy(&self) -> f64 { // &self is like this in c#, & means its borrowing
        // if needing to edit the self then it would be &mut self
        const PLANCK: f64 = 6.626e-34;
        PLANCK * self.frequency
    }
}

// Traits
// like a parent class (abstract class)
trait Describable { // Trait is a contract (any type that implements this trait has these methods)
    fn describe(&self) -> String;
}

impl Describable for Photon {
    fn describe(&self) -> String {
        format!("A photon with frequency {}", self.frequency)
    }
}

fn print_description(item: &impl Describable) { // accepts any item that implements Describable as long as it has describe() method
    // shared behaviour without needing OOP inheritance
    println!("{}", item.describe());
}