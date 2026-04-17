use std::i32;

fn main() {
    //---- immutability and mutable variables ----
    /*
        In Rust variables are 'immutable' by default,
        i.e their values cannot be changed once assigned.
        This is similar to some pure-functional
        languages like F# or Haskell.
     */
    let x = 1234;
    println!("The value of x = {x}");

    // now let us try to change the value
    //x = 4321;
    // compile time error: cannot change value
    // of immutable variable

    // If we need a variable whose value can be changed
    // it needs to be explicitly marked as 'mut' (mutable)
    let mut y = 6789;
    println!("The value of y = {y}");

    y = 6789 * 2;
    println!("new value of y = {y}");

    // ---- primitive data-types ----
    /*
        In Rust the primitive (scalar) types fall
        into the following categories:
        Integer (signed & unsigned)
        Float
        Boolean
        Char (Unicode)

        the Integer an Float has a set of specific
        types differentiated based on their size(bytes)
     */
    // Integer types
    let _i1: i8 = 23;                  // 8 bit signed int
    let _i2: i16 = -200;               // 16 bit signed int
    let _i3: i32 = 2i32.pow(30);  // bit signed int
    // rust does not have an operator for
    // raising to a power, instead uses
    // functions for each base type
    // <base>.pow(<exponent>)
    // Note: how we suffix the type to the base
    // e.g. 2i32 (i.e 2 of type i32)
    println!("The value of _i3 = {_i3}");
    // The value of _i3 = 1073741824
    let i32min = i32::MIN;
    let i32max = i32::MAX;
    println!("The range of i32 = [{i32min},{i32max}]");
    // The range of i32 = [-2147483648,2147483647]

    //let _i4 : i64 = _i3 * _i3;
    // compiler error: cannot assign i32 to i64
    // Rust compiler is very strict
    //let _i4 : i64 = (_i3 * _i3) as i64;
    // we need explicit casting

    let _i5: i128 = -1 * 2i128.pow(125);   // 128 bit signed
    println!("The value of _i5 = {_i5}");

    // unsigned integers
    let _u1: u8 = 255;        // 8 bit unsigned
    //let _u2 : u16 = -256;
    // compiler error: unsigned types cannot be negative

    let _u2: u32 = 2u32.pow(31) + (2u32.pow(31) - 1);
    println!("The value of _u2 = {_u2}");
    // The value of _u2 = 4294967295
    let u32min = u32::MIN;
    let u32max = u32::MAX;
    println!("The range of u32 = [{u32min},{u32max}]");
    // The range of u32 = [0,4294967295]

    let _u3: u32 = 0xFFFF;      // in Hexadecimal literal
    println!("The value of _u3 = {_u3}");
    // The value of _u3 = 65535 (decimal format)
    println!("The value of _u3 = {_u3:x}");
    // The value of _u3 = ffff (hex small format)
    println!("The value of _u3 = {_u3:X}");
    // The value of _u3 = FFFF (hex capital format)
    println!("The value of _u3 = {_u3:b}");
    // The value of _u3 = 1111111111111111 (binary format)
    println!("The value of _u3 = {_u3:#b}");
    // The value of _u3 = 0b1111111111111111 (binary with prefix format)
    println!("The value of _u3 = {_u3:032b}");
    // The value of _u3 = 00000000000000001111111111111111 (0 padded binary)
    println!("The value of _u3 = {_u3:#o}");
    // The value of _u3 = 0o177777 (octal with prefix)

    // Note: how we use _<varname> format, to prefix
    // some variables with '_'.
    // This is so that the compiler does not
    // complain that we have unused variables
    // In actual code, we should never have 
    // un-used variables.
    // We use it here only to demonstrate
    // concepts without having to
    // force their usage always. 

    // real numbers (float and float double)
    let _f1: f32 = 22.0/7.0;
    println!("The value of _f1 = {_f1}");
    // The value of _f1 = 3.142857
    let f32min = f32::MIN;
    let f32max = f32::MAX;
    println!("The range of f32 = [{f32min},{f32max}]");
    // The range of f32 = [-340282350000000000000000000000000000000
    //,340282350000000000000000000000000000000]
    let f32max_len = f32::ceil( f32max.log10());
    println!("f32::MAX is a number with {f32max_len} digits");
    // f32::MAX is a number with 39 digits

    let _f2: f64 = 22.0/7.0;    // double precision float
    println!("The value of _f2 = {_f2}");
    // The value of _f2 = 3.142857142857143
    let f64max = f64::MAX;
    let f64max_len = f64::ceil( f64max.log10());
    println!("f64::MAX is a number with {f64max_len} digits");
    // f64::MAX is a number with 309 digits

    // boolean
    let _b1 = true;
    let _b2= !_b1;

    // character
    let _c1 = 'A';
    // using unicode points
    let _c2: char = '\u{263A}';
    println!("{_c2}"); // ☺
    let _c3: char = '\u{2665}';
    println!("{_c3}"); // ♥
    let _c4: char = '\u{41}';
    println!("{_c4}"); // A
    let _c5: char = '🦀';
    println!("{_c5}"); // 🦀

    //---- constants ----
    /*
        Constants are assigned at compile time.
        They do Not have type inference, their
        value and type needs to be provided 
        explicitly and cannot be changed later.
        They can have expressions and those are
        computed and set at compile time.
        This improves performance efficiency.
     */
    const MILLI_SECONDS: i32 = 1000;
    const MICRO_SECONDS: i32 = MILLI_SECONDS * 1000;
    println!("{MILLI_SECONDS} & {MICRO_SECONDS}"); 

    //---- variable shadowing ----
    /*
        Rust allows us to redeclare a variable
        with the same name again in the same scope!
        With this the variable name (identifier)
        is associated with a new memory location
        and the a value is bound to it.
        In code it is the same identifier
        but in memory it is a completely new
        memory.
        This redeclaration of the same identifier
        is called variable shadowing. 
     */
    let x: i32 = 100;
    let y: i32 = 10;
    println!("1) x = {x}; y = {y}");
    // 1) x = 100; y = 10

    let x: i32 = -255;
    let y: f32 = 22.0/7.0;
    println!("2) x = {x}, y = {y}");
    // 2) x = -255, y = 3.142857
    // new x & y shadow previous ones

    // introduce a nested scope
    {
        let x: i32 = -22/7;
        let y: char = '\u{300A}';
        println!("3) x = {x}, y = {y}");
        // 3) x = -3, y = 《
    }
    println!("4) x = {x}, y = {y}");
    // 4) x = -255, y = 3.142857
    // same as 2)
}
