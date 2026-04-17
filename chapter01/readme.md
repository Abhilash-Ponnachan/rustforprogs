# Chapter 01 — Foundations for Experienced Programmers

A practical introduction to Rust for developers who already know how to code.

This chapter focuses on Rust’s core syntax and foundational ideas, emphasizing how Rust differs from languages like C, C++, Java, Go, Python, or JavaScript. The examples in src/main.rs are intentionally small and hands-on so you can run, modify, and experiment with them.

## Learning goals

By the end of this chapter, you should understand:

- Rust’s basic syntax and structure
- Variables and mutability
- Scalar and compound types
- Functions and expressions
- Control flow (if, loop, while, for)
- Printing and debugging
- The Rust mindset: safety, clarity, and explicitness

This chapter builds the foundation for deeper Rust concepts introduced in later chapters.

## Project structure

    chapter01/
    ├── Cargo.toml
    └── src/
        └── main.rs

Run the chapter with:

    cd chapter01
    cargo run

The main.rs file contains small, focused examples with inline comments explaining each concept.

## Variables and mutability

Rust variables are immutable by default, unlike many other languages:

    let x = 10;      // immutable
    let mut y = 20;  // mutable

This encourages safer, more predictable code.

## Basic types and type inference

Rust has strong static types, but also powerful inference:

    let n = 42;         // inferred as i32
    let pi: f64 = 3.14; // explicit annotation

You will encounter:

- integers (i32, u64, etc.)
- floats (f32, f64)
- booleans
- characters
- tuples
- arrays

## Functions and expressions

Rust functions are expression-oriented. The last expression in a function can be returned without a semicolon:

    fn add(a: i32, b: i32) -> i32 {
        a + b
    }

Rust’s design philosophy: everything is an expression.

## Control flow

Rust’s control flow is familiar but expression-driven.

if as an expression:

    let msg = if n > 0 { "positive" } else { "non-positive" };

Loops:

- loop (infinite loop)
- while
- for over ranges or iterators

Example:

    for i in 0..5 {
        println!("i = {}", i);
    }

## Printing and debugging

Rust uses macros for printing:

    println!("Hello, {}!", name);

Debug formatting uses {:?}:

    println!("Tuple: {:?}", (1, 2, 3));

This chapter includes examples demonstrating both.

## The Rust mindset

Throughout the examples, the comments highlight why Rust behaves the way it does:

- immutability by default
- explicit types when needed
- expression-oriented design
- compile-time guarantees
- clarity over cleverness

These ideas prepare you for Chapter 02, where ownership, borrowing, slices, enums, and pattern matching come into play.

## What to do next

After completing this chapter, you can:

- modify the examples
- add your own variables, loops, and functions
- convert statements into expressions
- experiment with type annotations

When you are ready, move on to Chapter 02, where Rust’s unique power really begins.

