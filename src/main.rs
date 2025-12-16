use metacall::{initialize, load, metacall};

fn main() {
    println!("before");
    // Initialize MetaCall at the top
    let _metacall = initialize().unwrap();

    println!("after");
    // Load the file
    load::from_single_file(load::Tag::Ruby, "sum.rb", None).unwrap();

    println!("after after after");
    // Call the sum function
    let sum = metacall::<f64>("sum", [1.0, 2.0]).unwrap();

    println!("after after after after");
    assert_eq!(sum, 3.0);
}
