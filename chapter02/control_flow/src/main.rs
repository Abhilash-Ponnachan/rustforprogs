fn main() {
    //---- Conditional flow ---- 
    // if-else
    /*
        'if-else' construct in Rust
        is very similar to Go.
        It has a syntax like
        if <condition_1> {
        } else if <condition_2> {
        } else {
        }

        Note that the <conditions> are
        not inside parentheses '()'.
        However if there are multiple
        conditions with logical operators
        then we need to separate them by '()'
     */
    let t = 35.23;
    if t >= 100.0 {
        println!("it's boiling.");
    } else if t >= 50.0 {
        println!("it's scalding hold.");
    } else if t >= 35.0 {
        println!("it's hot.");
    } else if t >= 20.0 {
        println!("it's warm enough.");
    } else if t >= 0.0 {
        println!("it's cold.");
    } else {
        println!("it's freezing");
    }
    // it's hot.

    // Logical combination
    if (t <= 100.0) && (t >=0.0) {
        println!("{t} is within range.");
    } else {
        println!("{t} is out of range.");
    }
    // 35.23 is within range.

    // if-else is an Expression
    /*
        if-else returns a value
        that can be assigned to a variable.
        It can be used directly as
        a ternary operator. 
     */
    let s = if t >= 100.0 {
        "boiling"   // >100
    } else if t >= 50.0 {
        "hot"       // >=50 <100
    } else if t >= 30.0 {
        "warm"      // >=30 <50
    } else if t >= 10.0 {
        "ok"        // >=10 <30
    } else if t > 0.0 {
        "cold"      // >0 <10
    } else {
        "freezing" // < 0
    }; // needs a ; because it's an expression
    // Note that we did Not have
    // declare 's' as 'mut' because
    // it gets assigned only once
    // with the evaluated expression
    println!("{t} is {s}");
    // 35.23 is warm

    // 'match' expression
    /*
        'match' expression in Rust is similar
        to 'switch' case in many other languages
        with some subtle differences.
        'match' construct compares a value
        against any number of specified 'patterns'
        and performs the 'action' for the first
        matching pattern. 

        general syntax is
        match <value>{
            <pattern_1> => { <action 1>},
            <pattern_2> => { <action 2>},
            _ => {<default action>}
        }
    */
    let mut x: i32 = 1;
    match x {
        0 => println!("off"),
        1 => println!("on"),
        _ => println!("undefined")        
    }
    // on

    /*
        In Rust 'match' is an expression, 
        so it's return can be assigned to 
        a variable.
     */
    let s: &str = match x {
        0 => "off",
        1 => "on",
        _ => "undefined"
    };
    println!("{s}");
    // on

    /*
        Unlike in 'C/C++' the 'pattern'
        can be more complex than simple literals.
        They can be list of literals,
        or range of numeric values,
        or guards.
     */
    x = 10;
    let s: &str = match x {
       0 | 10 => "off", // off if 1 OR 10
       1..=9 => "on",   // on for any int from 1 to 9
       _ => "undefined" // all other undefined 
    };
    println!("{s}");
    // off

    /*
        A "match guard" is when we add conditions
        to match patterns. This allows us to do
        more sophisticated matching than simple
        value comparisons.
        The syntax is
        match <value>{
            n if <condition_1 on n> => <expression_1>,
            n if <condition_2 on n> => <expression_2>
            _ => <default expression>
        } 
     */
    x = 43;
    let s: &str = match x {
        n if n % 10 == 0 => "off",
        n if n < 50 => "low",
        n if n > 50 => "high",
        _ => "undefined"
    };
    println!("{s}");
    // low

    // taking our previous example
    // of temperature
    let s = match t {
    n if n >= 100.0 => "boiling",
    n if n >= 50.0 => "hot",
    n if n >= 30.0 => "warm",
    n if n >= 10.0 => "ok",
    n if n >= 0.0 => "cold",
    _ => "freezing"
    };
    // a more cleaner representation 
    // with guards
    println!("{t} is still {s}");
    // 35.23 is still warm

    // a more Complex albeit contrived example
    // of match including combining pattern and
    // guards together using binding
    let s: &str = match x {
      43 => "the answer",
      // note this pattern/arm should come first
      // since 43 overlaps with range 1..=100
      // below if that arm precedes this this
      // arm will never be reached.
      // Be mindful of this logically.
      n @ 1..=100 if n % 7 == 0 => "lucky range",
      // note how 'n' is bound to the value
      // in range 1..=100 using '@' so that
      // it can be used in the guard 'n % 7 == 0'
      n if n < 0 && n % 2 == 0 => "negative even",
      _ => "other",
    };
    println!("{s}");    
    // the answer

    //---- Loops ----
    // 'while' loop
    /*
        Similar to other programming languages
        while <condition> {
            <loop body>
        }
     */
    let mut i = 0;
    println!();
    while i < 5 {
        print!("{i} ");
        i+= 1;
    }
    // 0 1 2 3 4 
    println!("after while i = {i}");
    // after while i = 5

    // Named loops
    /*
        'while' loops in Rust can
        be named (labelled), and within
        the body we can 'break' from a 
        named loop.
        This really only makes sense if
        there are nested loops.
     */
    println!();
    i = 0;  // reset i
    'outer : while i < 5 {
        let mut j = 0;
        'inner: while j < 5 {
            if i == 4 {
                print!("(done) ");
                break 'outer;
                // break from outer loop
            }
            if i + j == 5 {
                print!("(beep) ");
                break 'inner;
                // break from inner loop
            }
            print!("({i}, {j}) ");
            j += 1;
        }
        i += 1;
    }
    println!();
    // (0, 0) (0, 1) (0, 2) (0, 3) (0, 4) (1, 0) 
    // (1, 1) (1, 2) (1, 3) (beep) (2, 0) (2, 1) 
    // (2, 2) (beep) (3, 0) (3, 1) (beep) (done) 
    /*
        Note the above seems like a rather 
        contrived example and as such, I would
        avoid using the construct as it can
        be difficult to reason about the control flow.
     */


    // 'loop' loop 
    /*
        This simply creates a block of code
        that loops without any explicit 
        boundary condition.
        This means it can result in an infinite
        loop, and any termination logic
        needs to be implemented within
        the block with a 'break' or 'return'
        statement.
     */
    i = 0; // reset i
    loop {
        print!("{i} ");
        i += 1;
        if i > 5{
            // terminal condition
            // without this it would
            // loop infinitely 
            break;
        }
    }
    // 0 1 2 3 4 5 
    println!();
    
    // loop as expression
    /*
        'loop' construct in Rust
        is expressions and that means
        they can be assigned to a variable.
        The final value 
        is returned as the expression value.
     */
    i = 0; // reset i
    let f = loop {
        print!("{i} ");
        i += 1;
        if i > 5{
            break i;
            // break with a value
        }
    }; // needs ; as it is an expression
    // 0 1 2 3 4 5 
    println!("final value of 'i' = {f}");
    // final value of 'i' = 6
    
    // 'for' loop
    /*
        As with more recent language trends
        'for' loop is a construct to 
        iterate over some 'iterable' collection.
        This means the collection must support
        the 'iterable<>' trait.
        (we will learn about traits later).
        This is similar to Python or Go
        collections that implement 'iterable'
        interfaces.
        Essentially it is the language supported
        implementation for the 'iterator'
        design pattern.
     */
    for i in 0..5{
        print!("{i} ");
    }
    // 0 1 2 3 4
    println!();
    /*
        Note how in this 'for' loop
        the variable 'i' is not declared
        as mutable.
        This is because in this case the 
        'iterator' of the range (0..5)
        is used to get the 'next' value
        in each iteration, and that values
        get's bound to variable 'i'.
        The compiler optimises to use the
        same location in the stack.
        
        Since it is a rebinding in each iteration
        there is no mutation of 'i'.
     */


}
