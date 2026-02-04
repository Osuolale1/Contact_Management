# CLI Contact Manager — v1
Simple Command-Line Contact Management System (Rust)

## Overview
Contact Manager is a CLI-based contact management system built in Rust. It demonstrates core contact storage and retrieval mechanisms:

- A modular architecture with separate concerns
- Custom error handling with typed errors
- CSV persistence for data storage
- Search functionality with case-insensitive matching

This version (v1) focuses on basic CRUD operations and forms a foundation for future expansions (database persistence, contact groups, import/export formats, etc).

## Features
- Add contacts with name, phone, and email
- View all contacts
- Edit existing contact information
- Delete contacts by name
- Search by name (case-insensitive)
- Search by email (case-insensitive)
- Auto-save to CSV on exit
- Load contacts from CSV on startup

## Data Model

### Contact
| Field  | Type   | Description          |
|--------|--------|----------------------|
| name   | String | Contact's full name  |
| phone  | String | Phone number         |
| email  | String | Email address        |

### ContactError (Enum)
```
NotFound | DuplicateName | InvalidEmail | InvalidPhone | CsvError | IoError
```

## Traits

### Serialize / Deserialize (via serde)
```rust
// Automatic CSV serialization for Contact struct
#[derive(Serialize, Deserialize)]
```

## Menu Operations

| Option | Action           | Description                              |
|--------|------------------|------------------------------------------|
| 1      | ADD CONTACT      | Add a new contact to the system          |
| 2      | VIEW ALL         | List all stored contacts                 |
| 3      | EDIT CONTACT     | Modify existing contact information      |
| 4      | DELETE CONTACT   | Remove a contact by name                 |
| 5      | SEARCH BY NAME   | Find contacts by name (case-insensitive) |
| 6      | SEARCH BY EMAIL  | Find contacts by email (case-insensitive)|
| 7      | SAVE TO CSV      | Manually save contacts to file           |
| 0      | EXIT             | Auto-save and close application          |

## Error Handling
This contact manager uses typed error handling:

- `NotFound` — Contact doesn't exist
- `DuplicateName` — Contact with same name already exists
- `InvalidEmail` — Email format validation error
- `InvalidPhone` — Phone format validation error
- `CsvError` — CSV parsing/writing errors
- `IoError` — File system errors

## Architecture

### Module Structure
```
src/
├── main.rs      # CLI loop & user interaction
├── lib.rs       # Module exports
├── contact.rs   # Contact, Contacts structs & methods
├── error.rs     # Custom error types & Result alias
├── helper.rs    # Helper functions (get_input)
└── test.rs      # Unit tests
```

### Data Flow
```
User Input → main.rs → Contacts methods → Error handling → Output
     ↓                       ↓
CSV File ←──── save_to_csv / load_from_csv
```

## Testing
Run the application with:
```bash
cargo run
```

Build the project:
```bash
cargo build
```

Release build:
```bash
cargo build --release
```

Run tests:
```bash
cargo test
```

## Toolchain Requirements

| Tool    | Version |
|---------|---------|
| Rust    | 1.70+   |
| Cargo   | 1.70+   |
| Edition | 2021    |

Ensure you have the latest stable Rust:
```bash
rustup default stable
rustup update
```

## Dependencies

| Crate  | Purpose                    |
|--------|----------------------------|
| csv    | CSV file read/write        |
| serde  | Serialization framework    |

## Future Roadmap

### Planned v2 — Validation
- Email format validation (regex)
- Phone number format validation
- Input sanitization

### Planned v3 — Enhanced Search
- Fuzzy search support
- Filter by multiple fields
- Sort options (name, email)

### Planned v4 — Contact Groups
- Create contact groups
- Assign contacts to groups
- Group-based operations

### Planned v5 — Advanced Features
- Multiple export formats (JSON, vCard)
- Import from various sources
- Contact merging/deduplication
- Backup/restore functionality

## User Stories Completed

### Stage 1
- [x] Add contacts with name, phone, and email
- [x] View all contacts

### Stage 2
- [x] Delete contacts by name
- [x] Edit existing contact information

### Stage 3
- [x] Search for contacts by name or email
- [x] Export contacts to CSV format

## Status
**Version:** v1 — CLI Contact Management
**Maturity:** Educational / Learning Project

## Built With
- Rust
- csv crate
- serde crate

## Project Layout
```
contact_management/
├── Cargo.toml      # Package manifest
├── Cargo.lock      # Dependency lock
├── README.md       # This file
├── contacts.csv    # Data storage file
└── src/
    ├── main.rs     # Entry point & CLI
    ├── lib.rs      # Library root
    ├── contact.rs  # Data structures
    ├── error.rs    # Error definitions
    ├── helper.rs   # Utilities
    └── test.rs     # Tests
```

## License
MIT
