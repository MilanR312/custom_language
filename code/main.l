


type u32 = 0..32;
type i32 = -16..15;
type Either = u32 | i32;
// syntax sugar for
enum Either {
    u32(u32),
    i32(i32)
}


fn serialize<T: type> -> code {
    let generics = T.generics();

    return {
        impl #generics Serialize for T {

        }
    }

}


struct Thingy{
    a: String,
    b: u32
}
serialize<Thingy>;



// default structs
struct Foo<T>{
    a: i32,
    b: T
}
type Foo1 = Foo<u32>;

// or like zig
fn Bar<T> -> type {
    struct {
        a: i32,
        b: T
    }
}
let comptime Bar1 = Bar<u32>;

// both Foo and Bar are given the comptime effect meaning they can only be called at compile time


// custom effect to say we access a http endpoint
effect http {
    // idk
}
struct HttpClient{
    ..
}
HttpClient causes http {

}



// async only functions
[async, http] fn fetch_async(){
}
// non async only functions

// !async optional
http fn fetch_sync() {

}
// maybe async functions
// when called in an async function this function is async
// when called in a non async function its sync
// effects are not used (!) by default
[http async?] 
fn fetch_api(){
    let url = ..;

    let result = when async {
        fetch_async().await
    } else {
        fetch_sync()
    }
}

// non async bar function
[!async ?console] fn bar ([mut] y: i32) {
    let x = HttpClient;
    with x {
        // in this scope the http effect exists

        // calls the sync version where await does nothing
        fetch_api().await;
    }

    y = 5;

    let [mut] x = 52;
    x = 2;

    when console { // if a console effect is detected run this code
        print("foo");
    }
}
