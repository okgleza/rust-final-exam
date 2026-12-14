use std::io::{self, Write};

// One student record
struct Student {
    name: String,
    id: String,
    course: String,
}

// Shows a message, then returns what the user typed
fn read_input(message: &str) -> String {
    print!("{}", message);
    io::stdout().flush().expect("Failed to show the message");

    let mut input = String::new();
    let bytes = io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    // 0 bytes means the input was closed (Ctrl+D or Ctrl+Z)
    if bytes == 0 {
        println!("\nInput closed. Goodbye!");
        std::process::exit(0);
    }

    input.trim().to_string()
}

// Keeps asking until the answer is not empty
fn read_required(message: &str) -> String {
    loop {
        let input = read_input(message);
        if !input.is_empty() {
            return input;
        }
        println!("This field cannot be empty.");
    }
}

// Returns the position of the student with this ID, if there is one
fn find_student(students: &[Student], id: &str) -> Option<usize> {
    for (index, student) in students.iter().enumerate() {
        if student.id.eq_ignore_ascii_case(id) {
            return Some(index);
        }
    }
    None
}

fn print_student(student: &Student) {
    println!("Name:       {}", student.name);
    println!("Student ID: {}", student.id);
    println!("Course:     {}", student.course);
}

fn add_student(students: &mut Vec<Student>) {
    println!("\n--- Add Student ---");
    let name = read_required("Name: ");
    let id = read_required("Student ID: ");

    // Two students cannot have the same ID
    if find_student(students, &id).is_some() {
        println!("A student with ID {} already exists.", id);
        return;
    }

    let course = read_required("Course: ");
    students.push(Student { name, id, course });
    println!("Student added successfully!");
}

fn display_students(students: &[Student]) {
    println!("\n--- All Students ({}) ---", students.len());

    if students.is_empty() {
        println!("No student records yet.");
        return;
    }

    for (index, student) in students.iter().enumerate() {
        println!("\nRecord #{}", index + 1);
        print_student(student);
    }
}

fn search_student(students: &[Student]) {
    println!("\n--- Search Student ---");
    let id = read_required("Enter Student ID: ");

    match find_student(students, &id) {
        Some(index) => {
            println!("\nStudent found:");
            print_student(&students[index]);
        }
        None => println!("No student found with ID {}.", id),
    }
}

fn main() {
    // The list of records (kept in memory while the program runs)
    let mut students: Vec<Student> = Vec::new();

    loop {
        println!("\n===== Student Information Management System =====");
        println!("1. Add student");
        println!("2. Display all students");
        println!("3. Search student by ID");
        println!("4. Exit");

        let choice = read_input("Choose an option (1-4): ");

        match choice.as_str() {
            "1" => add_student(&mut students),
            "2" => display_students(&students),
            "3" => search_student(&students),
            "4" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid choice. Please enter 1, 2, 3, or 4."),
        }
    }
}
