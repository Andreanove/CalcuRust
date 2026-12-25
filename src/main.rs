use std::io::{self, Write};

fn main() {
    let mut input = String::new();
    println!("=== Rust Calculator ===");
    println!(" 1. addition \n 2. subtraction \n 3. division \n 4. multiplication");
    print!("Input = ");
    io::stdout().flush().expect("Gagal Flush");
    io::stdin()
        .read_line(&mut input)
        .expect("Gagal membaca input");
    let choice: u8 = input.trim().parse().expect("error");
    let number = asking();
    match choice {
        1 => addition(number),
        2 => subtraction(number),
        3 => division(number),
        4 => multiplication(number),
        _ => println!("error"),
    }
}

fn addition(nums: [f64; 2]) {
    println!("Hasil = {}", nums[0] + nums[1]);
}

fn subtraction(nums: [f64; 2]) {
    println!("Hasil = {}", nums[0] - nums[1]);
}

fn division(nums: [f64; 2]) {
    println!("Hasil = {}", nums[0] / nums[1]);
}

fn multiplication(nums: [f64; 2]) {
    println!("Hasil = {}", nums[0] * nums[1]);
}

fn asking() -> [f64; 2] {
    let mut first_number = String::new();
    let mut second_number = String::new();
    print!("first number = ");
    io::stdout().flush().expect("Gagal Flush");
    io::stdin()
        .read_line(&mut first_number)
        .expect("Gagal baca input");
    print!("second number = ");
    io::stdout().flush().expect("Gagal Flush");
    io::stdin()
        .read_line(&mut second_number)
        .expect("Gagal baca input");

    let a: f64 = first_number.trim().parse().expect("Harus angka");
    let b: f64 = second_number.trim().parse().expect("Harus angka");

    [a, b]
}
