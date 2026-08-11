fn main() {
    println!("Hello, world!");
    unsafe_01();
}


fn unsafe_01(){
    let a:u8 = 0xff;
    let b: *const u8 = &raw const a;
    unsafe{
        println!("a = {:?} at {:x?}", *b, b);
    }

    let m: *const () =  main as *const () ;
    unsafe{        
        println!("main function={:?} at address {:x?}",*m, m);
    }

}