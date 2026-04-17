fn main() {
    println!("Hello World!");
    // using the 'println!() macro
    // to print to stdout

    /*
       println! and print! are macros
       hence the suffix '!'
       This means the are expanded out
       in place by the compiler

       Conceptually it expands out it
       something like

       std::io::stdout().write_fmt(format_args!("Hello {}", name));

       The reason why Rust uses macros for this
       is that it wants to static checking
       at compile time for the format specifiers
       and ensure that the values provided
       are indeed correct

       As a side note in Go
       fmt.Printf("%d", 3.45)
       will give format error because teh Go compiler
       does do static checking of format specifier
       at compile time, and hence uses a function
       However, this is a special handling of the 
       'Printf' function and is not a general 
       language behavior

       Rust relies on macros as general mechanism
       when it it cannot rely on functions for 
       compile time verification

     */
    
    // printing with format specifiers
    /*
        The 'print!()' & 'println!()' macros and
        the underlying 'format_args!()' macro all 
        support string interpolation and format
        specifiers to print formatted text
     */
    // to do this first we need some values
    let a = "Alpha";
    let b = true;
    let c = 13.75;

    // placeholder arguments - older style interpolation 
    println!("{}, {}, {}", a, b, c);
    // Alpha, true, 13.75

    // positioned arguments - position number
    // associated with the order of the value
    println!("{1}, {2}, {0}", a, b, c);
    // true, 13.75, Alpha

    // additional formatting {:<format style>}
    // more precise control like width, precision, alignment
    let d = 22.0 / 7.0;
    println!("{} ~ {:.2}", d, d);
    // 3.142857142857143 ~ 3.14 (two decimal places)
    println!("{} ~ {:8.2}", d, d);
    // 3.142857142857143 ~     3.14 (width of 8 padded with space)
    println!("{} ~ {:08.2}", d, d);
    // 3.142857142857143 ~ 00003.14 (width of 8 padded with 0s)
    println!("{} ~ '{:>8.2}'", d, d);
    // 3.142857142857143 ~ '    3.14' (right aligned)
    println!("{} ~ '{:<8.2}'", d, d);
    // 3.142857142857143 ~ '3.14    ' (left aligned)
    println!("{} ~ '{:^8.2}'", d, d);
    // 3.142857142857143 ~ '  3.14  ' (center aligned)
    println!("{} ~ '{:0^8.2}'", d, d);
    // 3.142857142857143 ~ '003.1400' (fill with 0 instead of space)
    println!("{} ~ '{:^+8.2}'", -d, -d);
    // -3.142857142857143 ~ ' -3.14  ' (show sign)

    // named arguments - newer syntax for formatting
    println!("{a}, {b}, {c}");
    // Alpha, true, 13.75
    // just use the values in place

    // works with additional formatting
    // {<value>:<format style>}
    println!("{d} ~ {d:08.3}");
    // 3.142857142857143 ~ 0003.143
    println!("{d} ~ '{d:^+8.2}'");
    // 3.142857142857143 ~ ' +3.14  '
    //Note: in named arguments we cannot
    // use {<expression>:<format style>}
    // for example {-d} or{-1*d} does not work
    // It is a safety feature of Rust
}



