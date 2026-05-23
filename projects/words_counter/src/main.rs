use std::fs;
use std::env;

fn main(){
    let args: Vec<String> = env::args().collect();

    if args.len()<2{
        println!("Please enter file name!");
    } 

    let contents = fs::read_to_string(&args[1]).unwrap();
    
    let mut count = 0;
    for _word in contents.split_whitespace(){
        count+=1;
    }
    println!("Word count: {}",count);
}