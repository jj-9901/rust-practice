use std::io;
use std::fs;
use std::io::Write;

struct Contacts{
    name:String,
    contact:String,
}

fn main(){
    
    let mut file = fs::OpenOptions::new().create(true).append(true).open("contacts.txt").expect("Could not open the file!");
   
    let mut new_contact = Contacts{
        name: String::from(""),
        contact: String::from(""),
    };

    println!("Enter contact name:");
    io::stdin().read_line(&mut new_contact.name).expect("Please enter something!");
    println!("Enter contact number:");
    io::stdin().read_line(&mut new_contact.contact).expect("Please enter something!");  
    
    writeln!(file,"{} , {}", &new_contact.name.trim(), &new_contact.contact.trim()).expect("Could not write to the file!");

    println!("Added {}!", &new_contact.name.trim());
    let contents = fs::read_to_string("contacts.txt").expect("Couldn't read file");

    println!("Full contacts list!\n{contents}");
    
}