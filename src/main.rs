
fn main() {
    
    let mut s = String::from("hello world");

    let word = first_word( &s); // word will get the value 5


    //s.clear(); // this empties th Sting making it equal to "" 
                //it also throws an error cause it's try to ,utate the String by clearing the data.


    println!("the first word is : {word}");

    //word still has the value 5, but s no longer has any content that we
    //could meaningfully use with the value 5 , so wordis now totally invalid

    //String Slices

    let a = String::from("hello world");

    //let hello = &s[0..5];

    let hello = &s[..5]; // same thing as the code above...you can drop the 0.

    let world = &s[6..11];

    let len = s.len();
    
    //let slice = &s[3..lens];

    let slice = &s[3..]; //same thing as the code before it. if last byte is included
                        // last range = length this means you can drop the trail

   // let slice_1 = &s[0..lens];

    let slice_1 = &s[..]; //Technically 0..lens is the same as .. This pick from the start to end.

    //Other Slices

    let a = [1,2,3,4,5];

    let slice_2 = &a[1..3];

}


fn first_word(s: &String) ->  &str{
    let byte = s.as_bytes();

    for(i, &item) in byte.iter().enumerate(){
        if item == b' '{
            return &s[0..i];
        }
    }

    //s.len() This can be rewritten as this &s[..]
    &s[..]
}
