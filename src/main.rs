use std::io::{self, Write};

/// Represents a single bill with a name and an amount.
struct Bill {
    name: String,
    amount: f64,
}

/// Main entry point for the Bill Manager application.
fn main() {
    let mut bills: Vec<Bill> = Vec::new();

    loop {
        clear_screen();
        show_menu();

        let choice = read_input("Enter your choice (1-3): ");

        match choice.as_str() {
            "1" => add_bill_flow(&mut bills),
            "2" => view_bills(&bills),
            "3" => {
                println!("\nExiting... Goodbye!");
                break;
            }
            _ => {
                println!("\nInvalid choice. Please try again.");
                pause();
            }
        }
    }
}

/// Displays the main menu options.
fn show_menu() {
    println!("=== Bill Manager (Stage 1) ===");
    println!("1) Add Bill");
    println!("2) View Bills");
    println!("3) Exit");
    println!("==============================");
}

/// Handles the logic for adding a new bill.
fn add_bill_flow(bills: &mut Vec<Bill>) {
    println!("\n--- Add New Bill ---");
    
    let name = loop {
        let n = read_input("Enter bill name: ");
        if n.trim().is_empty() {
            println!("Error: Bill name cannot be empty.");
            continue;
        }
        break n;
    };

    let amount = loop {
        let a_str = read_input("Enter amount: ");
        match a_str.trim().parse::<f64>() {
            Ok(a) if a > 0.0 => break a,
            Ok(_) => println!("Error: Amount must be a positive number."),
            Err(_) => println!("Error: Please enter a valid number for the amount."),
        }
    };

    bills.push(Bill { name, amount });
    println!("\nBill added successfully!");
    pause();
}

/// Displays all bills in the list.
fn view_bills(bills: &Vec<Bill>) {
    println!("\n--- Your Bills ---");
    
    if bills.is_empty() {
        println!("No bills yet.");
    } else {
        println!("{:<5} {:<20} {:<10}", "ID", "Name", "Amount");
        println!("{}", "-".repeat(35));
        for (index, bill) in bills.iter().enumerate() {
            println!(
                "{:<5} {:<20} ${:<10.2}",
                index + 1,
                bill.name,
                bill.amount
            );
        }
    }
    
    println!("\nTotal Bills: {}", bills.len());
    pause();
}

/// Helper function to read a line of input from the user.
fn read_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().expect("Failed to flush stdout");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input.trim().to_string()
}

/// Clears the terminal screen.
fn clear_screen() {
    // This sends ANSI escape codes to clear the screen and reset cursor position.
    // Works on most modern terminals.
    print!("\x1B[2J\x1B[1;1H");
    io::stdout().flush().expect("Failed to flush stdout");
}

/// Pauses the program until the user presses Enter.
fn pause() {
    println!("\nPress Enter to continue...");
    let mut _dummy = String::new();
    io::stdin().read_line(&mut _dummy).ok();
}
