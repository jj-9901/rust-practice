use std::io;
use regex::Regex;

fn main(){
    let re = Regex::new(r"(\d+\.?\d*)\s*([*+/%\-])\s*(\d+\.?\d*)").unwrap();

    println!("Enter your expression: ");
    let mut exp = String::new();
    io::stdin().read_line(&mut exp).expect("Failed to read!");
    let exp = exp.trim();

    let caps = re.captures(exp).expect("Wrong expression format!");
    let a : f64 = caps[1].parse().unwrap();
    let b : f64 = caps[3].parse().unwrap();
    let op = &caps[2];

    match op{
        "*" => println!("{}",a*b),
        "+" => println!("{}",a+b),
        "-" => println!("{}",a-b),
        "/" => println!("{}",a/b),
        "%" => println!("{}",a%b),
        _ => println!("Does not match any!"),
    }
}