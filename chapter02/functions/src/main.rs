fn main() {
    // using/invoking declared function
    let r = add_ints(13, 87); 
    println!("{r}");
    // 100

    let x = 133;
    let (l, u) = get_boundaries(x, 23);
    println!("[{l}, {x}, {u}]");
    // [110, 133, 156]
}

// declaring functions
/*
    We use the 'fn' keyword 
    followed by the <function_name>
    and the '(<parameter list>)' and
    '->' <return type> followed
    by the body within '{}'.

    If there are no parameters we 
    can leave that empty '()', otherwise
    we need to specify them along with 
    their types (types are not inferred
    in the case of parameters).

    if there is nothing returned then we 
    can omit the return type.
 */

 fn add_ints(a: i32, b: i32) -> i32{
    return a + b;

    // the last line of a Rust function
    // can omit the 'return' and the ';'
    // above line could be
    // a + b
 }

 // returning multiple values
 /*
    Rust does Not have default 
    capability to return multiple
    values (like Go).
    However it is simple enough to
    achieve using compound types,
    most commonly tuples.
  */
  fn get_boundaries(x: i32, d: i32) -> (i32, i32){
    (x - d, x + d)
    // return +/- delta from 'x'
  }

  // TODO : more about functions later
  // variadic functions? maybe macros!
  // first-class functions