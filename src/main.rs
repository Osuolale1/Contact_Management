// Project 8: Contact Manager
//
// Summary:
//   Create a command line contact management application that stores
//   and manages contact information. This project focuses on string
//   manipulation, trait implementations, and file I/O operations.
//
// User stories:
// * Stage 1:
//   - I want to add contacts with name, phone, and email. yes
//   - I want to view all contacts. yes
// * Stage 2:
//   - I want to delete contacts by name. yes
//   - I want to edit existing contact information. yes
// * Stage 3:
//   - I want to search for contacts by name or email. yes
//   - I want to export contacts to CSV format. yes
//
// Tips:
// * Create a Contact struct with name, phone, and email fields. yes
// * Implement an ExportCSV trait for data export functionality.   🙂‍↔️
// * Implement a Searchable trait for finding contacts. 🫠
// * Use string manipulation for formatting and parsing data. 😒
// * A HashMap keyed by contact name makes editing easier. yes
// * Consider validation for phone and email formats. 😏

use contact_management::contact::{Contact, Contacts, CSV_FILE};
 use contact_management::helper::*;
use std::io::stdin;

fn main() {
    // Load existing contacts from CSV
    let mut contacts = match Contacts::load_from_csv(CSV_FILE) {
        Ok(c) => c,
        Err(e) => {
            println!("Error loading contacts: {}", e);
            Contacts::new()
        }
    };
    println!(
        "\n Loaded {} contacts from {}",
        contacts.data.len(),
        CSV_FILE
    );

    loop {
        println!("\n=== CONTACT MANAGEMENT APPLICATION ===");
        println!("1. ADD CONTACT");
        println!("2. VIEW ALL CONTACTS");
        println!("3. EDIT CONTACT");
        println!("4. DELETE CONTACT");
        println!("5. SEARCH BY NAME");
        println!("6. SEARCH BY EMAIL");
        println!("7. SAVE TO CSV");
        println!("0. EXIT");
        println!("");

        let mut user_choice = String::new();
        stdin().read_line(&mut user_choice).expect("Invalid Input");

        let user_input: u8 = match user_choice.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("\n Invalid Input");
                continue;
            }
        };

        match user_input {
            1 => {
                println!("Enter name:");
                let name = get_input()
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .to_uppercase();
                println!("Enter phone:");
                let phone = get_input();
                println!("Enter email:");
                let email = get_input();

                let contact = Contact { name, phone, email };
                match contacts.add_contact(contact) {
                    Ok(_) => println!("\n Contact added successfully!"),
                    Err(e) => println!("\n Error: {}", e),
                }
            }
            2 => {
                contacts.view_all();
            }
            3 => {
                println!("Enter name of contact to edit:");
                let name = get_input();
                println!("Enter new phone:");
                let phone = get_input();
                println!("Enter new email:");
                let email = get_input();
                println!("Enter new name:");
                let new_name = get_input();

                match contacts.edit_contact(&name, phone, email, new_name) {
                    Ok(_) => println!("\n Contact updated successfully!"),
                    Err(e) => println!("\n Error: {}", e),
                }
            }
            4 => {
                println!("\n Enter name of contact to delete:");
                let name = get_input();

                match contacts.delete_contact(&name) {
                    Ok(_) => println!("\n Contact deleted successfully!"),
                    Err(e) => println!("\n Error: {}", e),
                }
            }
            5 => {
                println!("\n Enter name to search:");
                let name = get_input();
                let results = contacts.search_by_name(&name);

                if results.is_empty() {
                    println!("\n No contacts found.");
                } else {
                    for contact in results {
                        println!("");
                        println!("Name:  {}", contact.name);
                        println!("Phone: {}", contact.phone);
                        println!("Email: {}", contact.email);
                        println!("");
                    }
                }
            }
            6 => {
                println!("\n Enter email to search:");
                let email = get_input();
                let results = contacts.search_by_email(&email);

                if results.is_empty() {
                    println!("\n No contacts found.");
                } else {
                    for contact in results {
                        println!("");
                        println!("Name:  {}", contact.name);
                        println!("Phone: {}", contact.phone);
                        println!("Email: {}", contact.email);
                        println!("");
                    }
                }
            }
            7 => match contacts.save_to_csv(CSV_FILE) {
                Ok(_) => println!("Contacts saved to {}!", CSV_FILE),
                Err(e) => println!("Error saving: {}", e),
            },
            0 => {
                // Auto-save on exit
                let _ = contacts.save_to_csv(CSV_FILE);
                println!("\n Contacts saved. Goodbye!");
                break;
            }
            _ => {
                println!("\n Invalid option. Select 0-7.");
            }
        }
    }
}

