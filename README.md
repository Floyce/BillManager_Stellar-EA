# Bill Manager - Interactive CLI Expense Tracker

A command-line bill management application built in Rust that allows users to track, organize, and manage their expenses interactively.

## Project Overview

This project was developed as part of a Rust programming course, demonstrating core concepts including structs, vectors, input handling, error management, and interactive CLI design.

## Features

### Stage 1 (Complete)
-  **Add Bills**: Add new bills with name and amount
-  **View Bills**: Display all bills with formatted amounts and running total

### Stage 2 (Complete)
- **Remove Bills**: Delete unwanted bills by ID with confirmation

### Stage 3 (Complete)
- **Edit Bills**: Modify existing bill names and/or amounts
- **Cancel Changes**: Ability to back out of edits without saving
- **Keep Values**: Press Enter to retain current values during editing

## Installation & Setup

### Prerequisites
- [Rust](https://www.rust-lang.org/tools/install) (1.70 or later)
- Cargo (comes with Rust)

### Installation Steps

```bash
# Clone the repository
git clone https://github.com/Floyce/BillManager_Stellar-EA.git

# Navigate to project directory
cd BillManager_Stellar-EA

# Build the project
cargo build

# Run the application
cargo run
