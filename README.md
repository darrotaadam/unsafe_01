# POV J'essaie de comprendre la gestion de mémoire en rust | et unsafe rust 
**Trouver le code a partir de main**
![main](main_debug.jpg)


## Test 01
**Créer des pointeurs**
```rust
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
```

**Utiliser cargo-asm pour désassembler une fonction :**   
`cargo add cargo-asm`  
```powershell
PS D:\Rust\unsafe_01> cargo asm
<() as core[3b42104b74debb2e]::fmt::Debug>::fmt
<*const u8 as core[3b42104b74debb2e]::fmt::Debug>::fmt
<std[fc79cc53f84b73ec]::rt::lang_start<()>::{closure#0} as core[3b42104b74debb2e]::ops::function::FnOnce<()>>::call_once::{shim:vtable#0}
<u8 as core[3b42104b74debb2e]::fmt::Debug>::fmt
std[fc79cc53f84b73ec]::rt::lang_start::<()>
std[fc79cc53f84b73ec]::rt::lang_start::<()>::{closure#0}
std[fc79cc53f84b73ec]::sys::backtrace::__rust_begin_short_backtrace::<fn(), ()>
unsafe_01[6176ccb230e986f6]::main

PS D:\Rust\unsafe_01> cargo asm unsafe_01[6176ccb230e986f6]::main
unsafe_01[6176ccb230e986f6]::main:
 push    rsi
 sub     rsp, 96
 lea     rcx, [rip, +, anon.679b48d870f19df4d83d74341b38e7b6.1]
 mov     edx, 29
 call    std[fc79cc53f84b73ec]::io::stdio::_print
 mov     byte, ptr, [rsp, +, 47], -1
 lea     rax, [rsp, +, 47]
 mov     qword, ptr, [rsp, +, 80], rax
 mov     qword, ptr, [rsp, +, 48], rax
 lea     rax, [rip, +, _RNvXsU_NtNtCs55qC6OcLGgs_4core3fmt3numhNtB7_5Debug3fmt]
 mov     qword, ptr, [rsp, +, 56], rax
 lea     rax, [rsp, +, 80]
 mov     qword, ptr, [rsp, +, 64], rax
 lea     rsi, [rip, +, _RNvXsp_NtCs55qC6OcLGgs_4core3fmtPhNtB5_5Debug3fmtCs8mNx0rvWgeg_9unsafe_01]
 mov     qword, ptr, [rsp, +, 72], rsi
 lea     rcx, [rip, +, anon.679b48d870f19df4d83d74341b38e7b6.2]
 lea     rdx, [rsp, +, 48]
 call    std[fc79cc53f84b73ec]::io::stdio::_print
 lea     rax, [rip, +, _RNvCs8mNx0rvWgeg_9unsafe_014main]
 mov     qword, ptr, [rsp, +, 88], rax
 mov     qword, ptr, [rsp, +, 48], rax
 lea     rax, [rip, +, _RNvXss_NtCs55qC6OcLGgs_4core3fmtuNtB5_5Debug3fmt]
 mov     qword, ptr, [rsp, +, 56], rax
 lea     rax, [rsp, +, 88]
 mov     qword, ptr, [rsp, +, 64], rax
 mov     qword, ptr, [rsp, +, 72], rsi
 lea     rcx, [rip, +, anon.679b48d870f19df4d83d74341b38e7b6.3]
 lea     rdx, [rsp, +, 48]
 call    std[fc79cc53f84b73ec]::io::stdio::_print
 nop
 add     rsp, 96
 pop     rsi
 ret
```

**Remarques :**   
* LLVM a ajouté le contenu de la fonction *unsafe_01()* à *main()*car elle n'est appelée qu'une fois, ne renoie rien et n'a pas de paramètres, et est petite.
* A chaque appel à la macro *println!()* on voit plusieurs ajouts de symbols 'fmt' en paramètres de *std[...]::io::stdio::_print()* : ce sont les différentes implémentations de *Display* / *Debug* fournies à *_print* pour le formattage de chaque paramètre *{}* / *{:?}* : 
    ```rust
    println!("a = {:?} at {:x?}", *b, b);   // utilise 2 formatteurs différents
    ```
    ```assembly
    lea     rax, [rip, +, _RNvXsU_NtNtCs55qC6OcLGgs_4core3fmt3numhNtB7_5Debug3fmt]
    mov     qword, ptr, [rsp, +, 56], rax
    ...
    lea     rsi, [rip, +, _RNvXsp_NtCs55qC6OcLGgs_4core3fmtPhNtB5_5Debug3fmtCs8mNx0rvWgeg_9unsafe_01]
    mov     qword, ptr, [rsp, +, 72], rsi
    ...
    call    std[fc79cc53f84b73ec]::io::stdio::_print
    ```

* Créer un *raw pointer* est safe, ce qui est unsafe c'est de le *déréférencer* : 
    ```rust
    let b: *const u8 = &raw const a;
    unsafe{
        println!("a = {:?} at {:x?}", *b, b);
    }
    ```

* Les variables sont allouées sur la stack : 




**Stack vs Heap allocation**   
Prenons l'exemple suivant: 
```rust
// sphere.rs
pub struct Sphere {
    pub center:(f32,f32,f32),
    pub radius:f32,
}
impl Sphere{
    pub fn new(center:(f32,f32,f32), radius:f32)->Sphere{
        Sphere{center, radius}
    }
}


// main.rs
fn main(){
    let a = Sphere{    center:(0f32, 0f32, 0f32), radius:10f32  }  ;
    let b = Sphere::new(    (0f32, 0f32, 0f32), 10f32  );
}
```
* Dans les deux cas *a* et *b* sont allouées sur la stackframe de *main*.
* Pour *b* et l'appel à *Sphere::new* main fournit lors de l'appel un pointeur vers un espace capable de contenir une *Sphere*, c'est à cette addresse que la fonction *new* va écrire la structure.
* On peut retenir : `Une fonction qui crée et renvoie un type T attend un espace size(T) chez l'appelant pour écrire, à moins que size(T) soit assez petit pour passer dans des registres que l'appelant déverse alors soit dans un espace sur la stackframe ou dans un buffer de la heap`











## Test 02

**Lire en mémoire**

```rust
fn unsafe_02(){
    let m = main as *const [u8;16]; // slice de 16 bytes non signés

    unsafe{
        println!("main function code starts with {:x?} \nat address {:x?}",*m, m);
    }
}
```

`main function code starts with [56, 57, 53, 48, 83, ec, 60, 48, 8d, d, 82, 63, 1, 0, ba, 1d] at address 0x7ff7728d1030`

![main_bytes](main_disas_bytes.jpg)