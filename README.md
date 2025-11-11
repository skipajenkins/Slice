
# 🦀 Slice in Rust

---

This project explores **slices** in Rust — a powerful feature that lets you reference contiguous sections of data without taking ownership.  
It builds upon the concepts of **ownership**, **borrowing**, and **references**, and demonstrates how to safely work with substrings and array segments.

---

## ⚙️ Setting Up the Environment

Before running the code, ensure that both **Rust** and **Cargo** are installed on your system.

### Step 1: Check Installation

```bash
rustc --version
cargo --version
```
If you don’t have Rust installed, use the official installer:

```bash
curl https://sh.rustup.rs -sSf | sh
```
Then verify your installation again.

### 📁 Step 2: Create the Project
Use Cargo to create a new Rust project:

```bash
cargo new Slice
```
Navigate into the project folder:

```bash
cd Slice
```
Replace the contents of src/main.rs with the following code.

---

### 📜 Rust Code
rust
```bash
fn main() {
    let mut s = String::from("hello world");

    let word = first_word(&s); // Gets the first word as a string slice

    // s.clear(); // Uncommenting this line will cause a compiler error
                  // because you can’t mutate a string while a slice exists.

    println!("The first word is: {word}");

    // Working with string slices
    let hello = &s[..5];
    let world = &s[6..11];
    let len = s.len();

    let slice = &s[3..];   // Slice from index 3 to end
    let slice_1 = &s[..];  // Slice of the entire string

    // Array slices
    let a = [1, 2, 3, 4, 5];
    let slice_2 = &a[1..3];

    println!("Array slice: {:?}", slice_2);
}

fn first_word(s: &String) -> &str {
    let byte = s.as_bytes();

    for (i, &item) in byte.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..] // Return the whole string if no space is found
}
```

### ▶️ Step 3: Build and Run
🧱 Build the project
```bash
cargo build
```
🎬 Run the code
```bash
cargo run
```

---

## 🧠 Key Concepts Explained
Concept	Description
Slice (&[T])	A reference to a contiguous sequence of elements in a collection (e.g., part of a string or array).
String Slice (&str)	A reference to a portion of a string, often used for substring extraction.
Immutable Reference	Slices are references, meaning they cannot modify the underlying data.
Borrow Checker	Prevents modifying (mutating) data while slices exist, ensuring memory safety.
Array Slice (&[T])	Similar to string slices but for arrays, allowing partial array referencing.

---

## 🧩 Example Output
```bash
The first word is: hello
Array slice: [2, 3]
```
If you try to uncomment the s.clear() line, Rust’s borrow checker will prevent the program from compiling:

```bash
error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
```
This demonstrates Rust’s compile-time safety guarantees — ensuring you never access invalid memory.

---

## 🔍 How It Works
String Creation

rust
```bash
let mut s = String::from("hello world");
```
A mutable string is created on the heap.

Slicing

rust
```bash
let word = first_word(&s);
```
The function returns a string slice (&str) pointing to a part of the original string.

Borrowing Rules
Because a slice is an immutable reference, you cannot modify the string (s.clear()) while the slice exists.

Finding the First Word
The first_word() function converts the string to bytes, iterates through them, and returns a slice up to the first space (' ').

Array Slices

rust
```bash
let a = [1, 2, 3, 4, 5];
let slice_2 = &a[1..3];
```

Works the same way for arrays — slices let you access parts of collections safely.

---

## 🧾 Summary
This project demonstrates:

How string slices and array slices work in Rust.

Why you can’t mutate data while a slice exists.

How Rust enforces memory safety at compile time.

Efficient substring access without copying data.

---

## 🚀 Future Enhancements
Add a function to return both first and last words using slices.

Extend examples to include vector slicing (Vec<T>).

Include runtime visualization of slice memory layout.

---

## 🦀 Built With
Rust

Cargo

---

## 📄 License
This project is open-source and available under the MIT License.
