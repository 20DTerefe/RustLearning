fn main() {
    // Ownership vs clone vs reference
    // let s1 = String::from("photon");
    // let s2 = s1.clone(); -- separate variable with own instance of value (responsible for gc)
    // let s2 = &s1; -- separate variable with viewing rights
    // println!("{}", s1);
    // println!("{}", s2);

    // Mutable references
    let mut count = 0;
    let r = &mut count;
    *r += 1; // the * "dereferences" r, "go to the value r points at and change it"
    print!("{}", count);
}
