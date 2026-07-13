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

    // Options
    let numbers = vec![1, 2, 3];
    let fourth = numbers.get(3);

    match fourth {
        Some(value) => println!("Found: {}", value),
        None => println!("Nothing there"),
    }
}
