use std::io;
use std::io::Read;

fn main() {
    println!("Globacom Schema Access System");
    println!("Select your role by number:");
    println!("1. Administrator");
    println!("2. Project Manager");
    println!("3. Employee");
    println!("4. Customer");
    println!("5. Vendor");

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");
    let choice: i32 = input.trim().parse().expect("Please type a  number in the list");

    let mut file = std::fs::File::open("globacom_dbase.sql").expect("Could not open staff dump file");
        let mut contents = String::new();
        file.read_to_string(&mut contents).expect("Could not read file contents");
        println!("{}", contents);

    if choice == 1 {
        println!("Welcome .. You are an administrator! Administrator: Access to the whole database structure.");
        println!("Tables available: staff, department, project, customer, dataplan");
    } else if choice == 2 {
        println!("HI! You are a project manager. Project Manager View: Accessing the Project table structure.");
    } else if choice == 3 {
        println!("HI!You are an employee!. Employee View: Accessing the Staff table structure.");
    } else if choice == 4 {
        println!(" Hola Customer! Customer View: Accessing the Customer table structure.");
    } else if choice == 5 {
        println!("Hola Vendor! Vendor View: Accessing the Dataplan table structure.");
    } else {
        println!("Invalid role entered! Access denied. You are not welcome here!");
    }
}