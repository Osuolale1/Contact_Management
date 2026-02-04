use crate::error::{ContactError, Result};
use csv::{Reader, Writer};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use std::path::Path;

pub const CSV_FILE: &str = "contacts.csv";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Contact {
    pub name: String,
    pub phone: String,
    pub email: String,
}

pub struct Contacts {
    pub data: HashMap<String, Contact>,
}

impl Contacts {
    pub fn new() -> Self {
        Self {
            data: HashMap::new(),
        }
    }

    pub fn add_contact(&mut self, contact: Contact) -> Result<()> {
        if self.data.contains_key(&contact.name) {
            return Err(ContactError::DuplicateName(contact.name));
        }
        self.data.insert(contact.name.clone(), contact);
        Ok(())
    }

    pub fn view_all(&self) {
        if self.data.is_empty() {
            println!("\n No contacts found.");
            return;
        }
        for (_, contact) in &self.data {
            println!("");
            println!("Name:  {}", contact.name);
            println!("Phone: {}", contact.phone);
            println!("Email: {}", contact.email);
            println!("");
        }
    }

    pub fn delete_contact(&mut self, name: &str) -> Result<()> {
        self.data
            .remove(name)
            .map(|_| ())
            .ok_or_else(|| ContactError::NotFound(name.to_string()))
    }

    pub fn edit_contact(&mut self, name: &str, phone: String, email: String, new_name: String) -> Result<()> {
        let contact = self
            .data
            .get_mut(name)
            .ok_or_else(|| ContactError::NotFound(name.to_string()))?;
        contact.name = new_name;
        contact.phone = phone;
        contact.email = email;
        Ok(())
    }

    pub fn search_by_name(&self, name: &str) -> Vec<&Contact> {
        let search = name.to_lowercase();
        self.data
            .values()
            .filter(|c| c.name.to_lowercase().contains(&search))
            .collect()
    }

    pub fn search_by_email(&self, email: &str) -> Vec<&Contact> {
        let search = email.to_lowercase();
        self.data
            .values()
            .filter(|c| c.email.to_lowercase().contains(&search))
            .collect()
    }

    // Save contacts to CSV file
    pub fn save_to_csv(&self, path: &str) -> Result<()> {
        let mut writer = Writer::from_path(path)?;
        for contact in self.data.values() {
            writer.serialize(contact)?;
        }
        writer.flush()?;
        Ok(())
    }

    // Load contacts from CSV file
    pub fn load_from_csv(path: &str) -> Result<Self> {
        let mut contacts = Contacts::new();

        if !Path::new(path).exists() {
            return Ok(contacts);
        }

        let file = File::open(path)?;
        let mut reader = Reader::from_reader(file);
        for result in reader.deserialize() {
            let contact: Contact = result?;
            contacts.data.insert(contact.name.clone(), contact);
        }
        Ok(contacts)
    }
}

