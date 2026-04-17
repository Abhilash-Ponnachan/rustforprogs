# Chapter 02 — Thinking in Rust: Ownership, Borrowing, Slices, Enums, and Pattern Matching

This chapter introduces the core ideas that make Rust fundamentally different from other languages. These concepts are what give Rust its safety guarantees and expressive power. The examples in src/main.rs are designed to be run and modified so you can see how Rust enforces correctness at compile time.

## Learning goals

By the end of this chapter, you should understand:

- Ownership and moves
- Borrowing and references
- Mutable vs immutable borrows
- Slices
- Enums with and without data
- Pattern matching with match
- Match guards, ranges, and destructuring

These concepts form the foundation of Rust’s memory model and type system.

## Project structure

    chapter02/
    ├── Cargo.toml
    └── src/
        └── main.rs

Run the chapter with:

    cd chapter02
    cargo run

The main.rs file contains examples demonstrating ownership, borrowing, enums, and match patterns.

## Ownership and moves

Rust enforces a strict ownership model. Each value has exactly one owner at a time.

Example of a move:

    let s1 = String::from("hello");
    let s2 = s1;   // ownership moves to s2
    // s1 is no longer valid here

This prevents double frees and data races at compile time.

## Borrowing and references

Instead of transferring ownership, you can borrow values:

    let s = String::from("hello");
    let len = calculate_length(&s);

    fn calculate_length(s: &String) -> usize {
        s.len()
    }

Borrowing lets you access data without taking ownership.

### Mutable borrows

Only one mutable borrow is allowed at a time:

    let mut x = 10;
    let y = &mut x;
    *y += 1;

This rule prevents data races.

## Slices

Slices let you reference a portion of data without copying:

    let arr = [1, 2, 3, 4];
    let slice = &arr[1..3];   // references elements 2 and 3

Slices are borrowed views into existing data.

## Enums

Rust enums can store data, making them more powerful than C-style enums.

    enum Message {
        Quit,
        Move { x: i32, y: i32 },
        Write(String),
        ChangeColor(i32, i32, i32),
    }

Enums allow you to model complex state cleanly.

## Pattern matching

The match expression lets you destructure and handle each variant:

    match msg {
        Message::Quit => println!("Quit"),
        Message::Move { x, y } => println!("Move to {}, {}", x, y),
        Message::Write(text) => println!("Text: {}", text),
        Message::ChangeColor(r, g, b) => println!("Color: {}, {}, {}", r, g, b),
    }

Match is exhaustive: all cases must be handled.

### Match guards

You can add conditions:

    match n {
        x if x < 0 => println!("negative"),
        x if x == 0 => println!("zero"),
        _ => println!("positive"),
    }

### Ranges and OR patterns

    match value {
        1..=5 => println!("small"),
        6 | 7 | 8 => println!("medium"),
        _ => println!("large"),
    }

## The Rust mindset

This chapter teaches the mental model Rust expects:

- Values have a single owner
- Borrowing gives temporary access
- Mutability is controlled
- Enums model state explicitly
- Pattern matching handles all cases
- The compiler prevents entire classes of bugs

These ideas are essential for writing safe, expressive Rust.

## What to do next

After completing this chapter, try:

- Adding new enum variants
- Writing functions that borrow instead of own
- Creating slices of strings and arrays
- Adding match arms with guards
- Destructuring more complex patterns

When you are ready, move on to Chapter 03 or begin applying these concepts in small Rust programs.

