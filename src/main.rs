fn main() {
    println!("Hello, world!");
    unsafe_01();
    unsafe_02();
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

fn unsafe_02(){
    let m = main as *const [u8;16];

    unsafe{
        println!("main function code starts with {:x?} \nat address {:x?}",*m, m);
    }
}