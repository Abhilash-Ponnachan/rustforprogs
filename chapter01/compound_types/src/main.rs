fn main() {
    //---- Compound types ----
    /*
        As opposed to 'scalar types' which hold
        single values, 'compound types' are 
        composite or collection of multiple values.
     */

    //---- Tuples ----
    /*
        They are fixed size collections (aggregates)
        that can hold values of different types 
     */
    let t1 = ("Alice", 23, false);
    // tuple that holds a record of values
    // type is automatically inferred as
    // (&str, i32, bool)

    //println!("t1 = {t1}");
    // will give error that type (&str, i32, bool)
    // does not implement std::fmt::Display trait

    // to use println!() with compound types
    // we need to use the std::fmt::Debug trait
    // This is similar to using fmt.Printf("%v", c)
    // in Go
    println!("t1 = {t1:?}");
    // t1 = ("Alice", 23, false)

    // functionally they are similar to Tuples
    // in Python though differ in static & strict type-checking
    // Tuples in Rust are stack allocated
    // and memory size needs to be known at compile time

    // Tuple de-structuring
    let (n1, a1, _) = t1;
    // each value in the tuple is
    // assigned to a corresponding variable.
    // note that we can ignore values 
    // using '_' just like in Go
    println!("{n1} is {a1} years old.");
    // Alice is 23 years old.

    // Element access
    // use the <tuple_name>.<index> syntax
    // to access corresponding element
    println!("{} is {}.", t1.0, t1.1);
    // Alice is 23.

    // Changing element values
    //t1.1 = 24;
    // Error: cannot modify immutable variable t1

    let mut t2 = ("Betty", 20, true);
    t2.1 = 21;
    println!("{} is {}.", t2.0, t2.1);
    // Betty is 21.
    // value has changed

    //---- Arrays ----
    /*
        Arrays are 'fixed' size collection of 
        values that have the same type.
     */
    let a1 = [11, 21, 31, 41, 51];
    // an array with of 5 i32 type values
    // type= [i32; 5]

    // printing requires debug (:?)
    // formatter
    println!("a1 = {a1:?}");
    // a1 = [11, 21, 31, 41, 51]

    // array also support de-structuring
    let [x1, x2, _, _, _] = a1;
    println!("a1[0] = {x1}, a1[1] = {x2}");

    // accessing elements 
    // <array>[<index>] syntax
    println!("a1[2] = {}, a1[3] = {}", a1[2], a1[3]);

    // modifying elements
    let mut a2 : [char; 3] = ['A', 'B', 'C'];
    a2[1] = 'Z';
    println!("a2[1] = {}", a2[1]);

    // initialising with same default value
    // assign [<value>; <count>]
    let mut a3 = [0.0; 5];
    println!("a3 = {a3:?}");
    // a3 = [0.0, 0.0, 0.0, 0.0, 0.0]
    a3[1] = a3[0] + 1.0;
    a3[2] = a3[1] + 1.0;
    println!("a3 = {a3:?}");
    // a3 = [0.0, 1.0, 2.0, 0.0, 0.0]

    // length of array
    println!("length of a3 = {}", a3.len());
    //length of a3 = 5

    // **(advanced) getting memory size
    // uses std::mem module and
    // size_of_val() function 
    println!("size of a3 = {} bytes", std::mem::size_of_val(&a3));
    //size of a3 = 40 bytes

    //---- Array Slices ----
    /*
        An 'array slice' is a reference to
        a contiguous subset (range) from
        an array.
        It uses the syntax
        <array_reference>[start_index..end_index(excluded)]
        It's a half open interval with
        the end excluded.
        If we need to include the end then we
        ned to prefix the end_index with '='
        <array_reference>[start_index..=end_index]

        Technically a slice is a fat pointer
        consisting of the address of the 
        first element and the size.

        Since a slice is a pointer it does
        not copy the values. It has 
        reference semantics.
     */
    let as1 = &a1[0..5];
    println!("slice &a1[0..5] = {as1:?}");
    //slice &a1[0..5] = [11, 21, 31, 41, 51]
    println!("slice &a1[0..3] = {:?}", &a1[0..3]);
    //slice &a1[0..3] = [11, 21, 31]
    println!("slice &a1[3..5] = {:?}", &a1[3..5]);
    //slice &a1[3..5] = [41, 51]
    println!("slice &a1[1..=3] = {:?}", &a1[1..=3]);
    //slice &a1[1..=3] = [21, 31, 41]

    // default index values if omitted
    // are start_index = 0
    // and end_index = length
    println!("slice &a1[1..] = {:?}", &a1[1..]);
    //slice &a1[1..] = [21, 31, 41, 51]
    println!("slice &a1[..] = {:?}", &a1[..]);
    //slice &a1[..] = [11, 21, 31, 41, 51]
    //same as &a1[0..5]

    // modifying values through slices
    let as3 = &mut a3[2..];
    // using '&mut a1[..]' syntax we have
    // got a mutable slice

    println!("as3 = {:?}", as3);
    //as3 = [2.0, 0.0, 0.0]
    as3[1] = 3.0;
    as3[2] = 4.0;
    println!("as3 = {:?}", as3);
    //as3 = [2.0, 3.0, 4.0]

    println!("original array a3 = {:?}", a3);
    //original array a3 = [0.0, 1.0, 2.0, 3.0, 4.0]
    // we see that the mutable reference 
    // slice 'as3' has modified the
    // original array

    //---- String type ----
    /*
        There are a few different types that support
        string data in Rust, each with it's own
        features and optimisation.
     */

    // String type
    /*
        String type is a heap-allocated
        growable, 'owned' buffer of UTF-8
        encoded text. It is the most 
        general and versatile
        type we need for handling and 
        manipulating string data.
     */
    let mut s1 = String::from("Hello");
    s1.push(' '); // append a space character
    println!("'{s1}'");
    //'Hello '
    s1.push_str("String!");
    println!("'{s1}'");
    //'Hello String!'
    s1.pop();
    println!("'{s1}'");
    //'Hello String'
    // It's heap-allocated and dynamic

    // &str type
    /*
        &str is a 'string slice' (which 
        is a reference + length) of an
        underlying string type which 
        could be a String, another &str
        or a string literal (&'static str).
        It is a borrowed view into
        the UTF-8 encoded text created 
        by String or string literals.

        An &str variable is immutable,
        i.e we cannot modify the data
        that string slice points to. 
     */
    let s2 = &s1[..s1.len()/2];
    println!("'{s2}'");
    //'Hello '
    let s3 = &s1[1..4];
    println!("'{s3}'");
    //'ell'
    let s4 = &s1[1..=4];
    println!("'{s4}'");
    //'ello'
    //Note: current versions of Rust
    //support half-open indexing with
    // inclusive end index

    // Beware of character boundary when 
    // using string slices!!
    // slice index work at byte level and 
    // do not take into account character
    // boundaries, which becomes a problem
    // with multi-byte characters in Unicode
    let _s5 = "héllo";
    //let s6 = &_s5[..2];
    //println!("'{s6}'");
    // This wil panic with error
    // byte index 2 is not a char boundary;
    // it is inside 'é' (bytes 1..3) of `héllo`

    // to get slicing at character 
    // offset level we need to use 'char_indices()'

    // &'static str (for literals and constants)
    /*
        "&'static str" is not necessarily
        a different type, it is in fact
        just "&str" but with a lifetime
        specified before it.

        Here "'static" lifetime means
        it lives throughout the duration
        of the program.
        It is coded into the program, gets embedded 
        into the binary and lives in the
        read-only segment of the process memory.
     */
    let _s7: &str = "Hello Literal";
    println!("'_s7' is of the type \"&'static str\"");


}
