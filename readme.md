# Rust for Programmers
*A practical, concept‑driven Rust learning workspace for experienced developers*

This repository is a guided, example‑driven journey through Rust, designed for programmers who already know languages like C, C++, Java, Go, Python, or JavaScript. Each chapter is a standalone crate that introduces a focused Rust concept through hands‑on code, commentary, and small experiments.

The goal is not only to learn Rust syntax, but to **think in Rust** — embracing ownership, borrowing, enums, pattern matching, and expressive type‑driven design.

---

# 📂 Repository Structure

| Folder | Description |
|--------|-------------|
| `chapter01/` | First steps with Rust: syntax, variables, functions, printing, and basic control flow. |
| `chapter02/` | Core Rust thinking: ownership, borrowing, slices, enums, and pattern matching. |
| `LICENSE` | Unlicense — this project is fully public domain. |
| `rustforprogs.code-workspace` | VS Code workspace configuration. |

Each chapter is a separate crate with its own `src/main.rs` and examples.

---

# 🎯 Learning Philosophy

This workspace is built around three principles:

## 1. **Learn by Doing**
Every chapter is a runnable crate. You learn concepts by writing and running code, not by reading theory.

## 2. **Learn by Contrast**
Concepts are explained in terms of how Rust differs from other languages you already know.

## 3. **Learn Idiomatic Rust**
The examples emphasize:
- expressive enums  
- safe ownership patterns  
- pattern matching  
- clear error handling  
- zero‑cost abstractions  
- immutability by default  

---

# 🧭 Chapter Summaries

## **Chapter 1 — Foundations for Experienced Programmers**
This chapter introduces Rust through the lens of someone who already knows how to program. It focuses on what’s *different* in Rust.

### Concepts Covered
- Variables & mutability  
- Basic types & type inference  
- Functions as expressions  
- Control flow (`if`, `loop`, `while`, `for`)  
- Printing & debugging  

This chapter builds comfort with Rust’s syntax and expression‑oriented style.

---

## **Chapter 2 — Thinking in Rust: Ownership, Borrowing, Enums, Match**
This chapter introduces Rust’s unique memory model and expressive type system.

### Concepts Covered
- Ownership and moves  
- Borrowing & references  
- Slices  
- Enums with and without data  
- Pattern matching (`match`)  
- Guards, ranges, OR‑patterns, and destructuring  

This is where Rust’s identity becomes clear: safety, expressiveness, and compile‑time guarantees.

---

# 🚀 How to Use This Repository

### Run a chapter
```bash
cd chapter01
cargo run

