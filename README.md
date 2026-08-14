# POV J'essaie de comprendre la gestion de mémoire en rust | et unsafe rust         (sur windows)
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


## Test 01.5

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
    let b = Sphere::new(    (1f32, 0f32, 0f32), 1f32);

    println!("size of Struct : {} bytes",size_of::<Sphere>());

    let a_bytes: *const [u8; size_of::<Sphere>()] = &raw const a as *const [u8; size_of::<Sphere>()] ;
    let b_bytes: *const [u8; size_of::<Sphere>()] = &raw const b as *const [u8; size_of::<Sphere>()] ;
    unsafe {
        println!("a content : {:02x?}", *a_bytes);
        println!("b content : {:02x?}", *b_bytes);
    }
}
```
```powershell
size of Struct : 16 bytes
a content : [00, 00, 00, 00, 00, 00, 00, 00, 00, 00, 00, 00, 00, 00, 20, 41]
b content : [00, 00, 80, 3f, 00, 00, 00, 00, 00, 00, 00, 00, 00, 00, 80, 3f]
```

* Dans les deux cas *a* et *b* sont allouées sur la stackframe de *main*.
* Pour *b* et l'appel à *Sphere::new* main fournit lors de l'appel un pointeur vers un espace capable de contenir une *Sphere*, c'est à cette addresse que la fonction *new* va écrire la structure.
* On peut retenir : `Une fonction qui crée et renvoie un type T attend un espace size(T) chez l'appelant pour écrire, à moins que size(T) soit assez petit pour passer dans des registres que l'appelant déverse alors soit dans un espace sur la stackframe ou dans un buffer de la heap`

**Désassemblage de main**
```powershell
cargo asm  structs_heap_stack_analys[aacea37e1bfb428b]::main
push    rsi
push    rdi
sub     rsp, 88
movaps  xmm0, xmmword, ptr, [rip, +, __xmm@41200000000000000000000000000000]   # --> 128 bits const for a
movaps  xmmword, ptr, [rsp, +, 48], xmm0                                       # --> rsp+48 = &a
movss   xmm0, dword, ptr, [rip, +, __real@3f800000]     # --> 1f32 (a.center.x)
movlps  qword, ptr, [rsp, +, 32], xmm0
mov     dword, ptr, [rsp, +, 40], 0
lea     rsi, [rsp, +, 72]   # --> &b   
lea     rdx, [rsp, +, 32]
movss   xmm2, dword, ptr, [rip, +, __real@3f800000]    # --> 1f32
mov     rcx, rsi   # passé en paramètre pour Sphere::new
call    <SphereLib[3d1823d501ffedf2]::Sphere>::new
lea     rax, [rip, +, anon.cece4c8855c026a467f5fd042c88a0cf.2]
mov     qword, ptr, [rsp, +, 32], rax
lea     rax, [rip, +, _RNvXsi_NtNtNtCs55qC6OcLGgs_4core3fmt3num3impjNtB9_7Display3fmt]
mov     qword, ptr, [rsp, +, 40], rax
lea     rcx, [rip, +, anon.cece4c8855c026a467f5fd042c88a0cf.3]
lea     rdx, [rsp, +, 32]
call    std[fc79cc53f84b73ec]::io::stdio::_print
lea     rax, [rsp, +, 48]  # --> &a
mov     qword, ptr, [rsp, +, 32], rax
lea     rdi, [rip, +, _RNvXsa_NtCs55qC6OcLGgs_4core5arrayAhj10_NtNtB7_3fmt5Debug3fmtCseFcySHoaEn7_25structs_heap_stack_analys]
mov     qword, ptr, [rsp, +, 40], rdi
lea     rcx, [rip, +, anon.cece4c8855c026a467f5fd042c88a0cf.4]
lea     rdx, [rsp, +, 32]
call    std[fc79cc53f84b73ec]::io::stdio::_print
mov     qword, ptr, [rsp, +, 32], rsi   # --> rsi inchangé (observé au débogueur) : rsp+72 : &b
mov     qword, ptr, [rsp, +, 40], rdi
lea     rcx, [rip, +, anon.cece4c8855c026a467f5fd042c88a0cf.5]
lea     rdx, [rsp, +, 32]
call    std[fc79cc53f84b73ec]::io::stdio::_print
nop
add     rsp, 88
pop     rdi
pop     rsi
ret
```

**Remarques sur le code généré :**
* Il s'agit du code avant la phase de link, donc le code du binaire final peut être différent si il y a des LTO (Linker-Time Optimization)
* On note plusieurs utilisations de *[rsp, +, 32]* en *qword* (8 octets) : Il s'agit d'un espace réutilisé pour plusieurs étapes du code et non d'une même donnée utile tout au long de la fonction
* Pour éviter les optimisations du linker et du compilateur j'ai rajouté ça dans le Cargo.toml : 
    ```
    [profile.release]
    lto = false         # désactive optimisations linker


    [lib]               # déplacement de la structure Sphere dans une lib à part pour éviter les raccourcis par le compilateur
    name = "SphereLib"
    path = "src/sphere.rs"
    ```
*Constante **41200000000000000000000000000000** pour a :*    
```asm
                        .rdata                                          XREF[1]:     main:140001036(R)  
                        __xmm@41200000000000000000000000000000
140017370 00              ??         00h
140017371 00              ??         00h
140017372 00              ??         00h
140017373 00              ??         00h
140017374 00              ??         00h
140017375 00              ??         00h
140017376 00              ??         00h
140017377 00              ??         00h
140017378 00              ??         00h
140017379 00              ??         00h
14001737a 00              ??         00h
14001737b 00              ??         00h
14001737c 00              ??         00h
14001737d 00              ??         00h
14001737e 20              ??         20h     
14001737f 41              ??         41h    A

```
*Constante **3f800000** pour 1f32 :*
```assembly
                        __real@3f800000                                 XREF[1]:     main:140001042(R)  
140017380 00 00 80 3f     undefined4 3F800000h
140017384 00              ??         00h
140017385 00              ??         00h
140017386 00              ??         00h
140017387 00              ??         00h
```
![IEEE-754](IEEE-754.jpg)

**Désassemblage de Sphere::new**
* Avec cargo asm : 
    ```powershell
    cargo asm '<SphereLib[9ea165d2d5592340]::Sphere>::new'       
    <SphereLib[9ea165d2d5592340]::Sphere>::new:
    # rcx   : *Sphere           = buffer struct 
    # xmm2  : f32               = radius
    # rdx   : *(f32,f32,f32)    = tuple (x,y,z)
    mov     ecx, dword, ptr, [rdx, +, 8]
    mov     dword, ptr, [rax, +, 8], ecx
    mov     rcx, qword, ptr, [rdx]
    mov     qword, ptr, [rax], rcx
    movss   dword, ptr, [rax, +, 12], xmm2
    ret
    ```
* Dans ghidra : 
    ```assembly
                            **************************************************************
                            * <SphereLib[3d1823d501ffedf2]::Sphere>::new                 *
                            **************************************************************
        140001350 48 89 c8        MOV        RAX,RCX                            # rax = *Sphere                 (avant initialisation)
        140001353 8b 4a 08        MOV        ECX,dword ptr [RDX + 0x8]          # ecx = z
        140001356 89 48 08        MOV        dword ptr [RAX + 0x8],ECX          # creation de sphere[8:12]      (sphere.center.z)
        140001359 48 8b 0a        MOV        RCX,qword ptr [RDX]                # rcx = (x,y)
        14000135c 48 89 08        MOV        qword ptr [RAX],RCX                # creation de Sphere[0:8]       (sphere.center.(x,y))
        14000135f f3 0f 11        MOVSS      dword ptr [RAX + 0xc],XMM2         # creation de Sphere[12:16]     (sphere.radius)
                    50 0c
        140001364 c3              RET

    ```


**Conclusion**
```
On a montré qu'une structure créée dans une fonction ou avec un constructeur est toujours allouée sur la stackframe de la fonction la plus basse qui la définit (ici main). Pour avoir une structure sur la heap il faudrait utiliser des Box, faire un appel à un allocateur dynamique type malloc, ou passer par le noyau (mmap / VirtualAlloc)  
```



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


## Test 03
**Lire la section .data**

```rust
fn unsafe_03(){
    let s:&str = ".data hook";
    let read_bytes = 10000;
    let data = s.as_ptr() as *const u8;

    unsafe{
        let buff:&[u8] = std::slice::from_raw_parts(data, read_bytes);
        
        for  i in (0..buff.len()).step_by(4) {
            let chunk = &buff[i..i+4];
            if let Ok(str) = std::str::from_utf8(chunk) {
                print!("{}", str.green());
            } else {
                print!("\\x{:02x?}\n", chunk);
            }
        }
        println!("\nat {:x?}",data);
    }
}
```
```powershell
.data hook
\x[61, 74, 20, c1]
 b\x[01, 0a, 00, c0]
\x\x[c3, 20, 00, 00]
k
\x[16, 2f, 46, f6]
\x[16, 2f, 46, f6]
C:\Users\Adam\.rustup\toolchains\stable-x86_64-pc-windows-msvc\lib/rustlib/src/rust\library\std\src\sync\once.rs\x[00, 00, 00, a8]
\x[b4, 30, 46, f6]
p\x[00, 00, 00, e2]
\x[00, 00, 00, a8]
\x[b4, 30, 46, f6]
p\x[00, 00, 00, e2]
1not implemented:\x[20, c0, 10, 20]
not a TrueColorC:\Users\Adam\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\colored-3.1.1\src\color.rsu\x[b5, 30, 46, f6]
]\x[00, 00, 00, 83]
12473589[0mC:\Users\Adam\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\colored-3.1.1\src\lib.\x[72, 73, 00, fc]
\x[b5, 30, 46, f6]
...
at 0x7ff64630b451
```

## Test 04
**Exécuter du bytecode sur la stack**
```rust
fn unsafe_04(){
    // credit: https://www.arsouyes.org/articles/2020/01_Shellcode_Windows/index.fr.html
    // execute calc.exe
    
    let static_shellcode:[u8;130] = [
        0xeb, 0x44, 0x5b, 0x33, 0xd2, 0x88, 0x53, 0x0b,
        0x53, 0xb8, 0x80, 0x22, 0xbf, 0x74, 0xff, 0xd0,
        0xeb, 0x45, 0x5b, 0x33, 0xd2, 0x88, 0x53, 0x0d,
        0x53, 0x50, 0xb8, 0xa0, 0x05, 0xbf, 0x74, 0xff,
        0xd0, 0xeb, 0x47, 0x5b, 0x33, 0xd2, 0x88, 0x53,
        0x08, 0xeb, 0x4d, 0x59, 0x33, 0xd2, 0x88, 0x51,
        0x04, 0x33, 0xd2, 0x6a, 0x05, 0x52, 0x52, 0x53,
        0x51, 0x52, 0xff, 0xd0, 0x33, 0xd2, 0x52, 0xb8,
        0x20, 0x4f, 0xbf, 0x74, 0xff, 0xd0, 0xe8, 0xb7,
        0xff, 0xff, 0xff, 0x53, 0x68, 0x65, 0x6c, 0x6c,
        0x33, 0x32, 0x2e, 0x64, 0x6c, 0x6c, 0x58, 0xe8,
        0xb6, 0xff, 0xff, 0xff, 0x53, 0x68, 0x65, 0x6c,
        0x6c, 0x45, 0x78, 0x65, 0x63, 0x75, 0x74, 0x65,
        0x41, 0x58, 0xe8, 0xb4, 0xff, 0xff, 0xff, 0x63,
        0x61, 0x6c, 0x63, 0x2e, 0x65, 0x78, 0x65, 0x58,
        0xe8, 0xae, 0xff, 0xff, 0xff, 0x6f, 0x70, 0x65,
        0x6e, 0x58];
    
    let mut shellcode_buff:[u8;0xff] = [0;0xff];
    let shellcode_ptr = shellcode_buff.as_mut_ptr();
    let mut aligned_shellcode_ptr = shellcode_ptr.align_offset(align_of::<u64>()) as *mut [u8;0xfe];
    
    unsafe {
        (*aligned_shellcode_ptr).copy_from_slice(&static_shellcode);
    }

    let shellcode: *const fn() = aligned_shellcode_ptr as *const fn() ;

    unsafe {
        (*shellcode)();
    }
}
```
***Ne fonctionne pas car la stack n'est pas exécutable***
```powershell
error: process didn't exit successfully: `target\debug\unsafe_01.exe` (exit code: 0xc0000005, STATUS_ACCESS_VIOLATION)
```
## Test 05
**Exécuter du bytecode dans un espace RWX alloué par l'API KERNEL32**

```rust
fn unsafe_05(){
    // credit: https://www.arsouyes.org/articles/2020/01_Shellcode_Windows/index.fr.html
    // execute calc.exe
    
    let static_shellcode:[u8;130] = [
        0xeb, 0x44, 0x5b, 0x33, 0xd2, 0x88, 0x53, 0x0b,
        0x53, 0xb8, 0x80, 0x22, 0xbf, 0x74, 0xff, 0xd0,
        0xeb, 0x45, 0x5b, 0x33, 0xd2, 0x88, 0x53, 0x0d,
        0x53, 0x50, 0xb8, 0xa0, 0x05, 0xbf, 0x74, 0xff,
        0xd0, 0xeb, 0x47, 0x5b, 0x33, 0xd2, 0x88, 0x53,
        0x08, 0xeb, 0x4d, 0x59, 0x33, 0xd2, 0x88, 0x51,
        0x04, 0x33, 0xd2, 0x6a, 0x05, 0x52, 0x52, 0x53,
        0x51, 0x52, 0xff, 0xd0, 0x33, 0xd2, 0x52, 0xb8,
        0x20, 0x4f, 0xbf, 0x74, 0xff, 0xd0, 0xe8, 0xb7,
        0xff, 0xff, 0xff, 0x53, 0x68, 0x65, 0x6c, 0x6c,
        0x33, 0x32, 0x2e, 0x64, 0x6c, 0x6c, 0x58, 0xe8,
        0xb6, 0xff, 0xff, 0xff, 0x53, 0x68, 0x65, 0x6c,
        0x6c, 0x45, 0x78, 0x65, 0x63, 0x75, 0x74, 0x65,
        0x41, 0x58, 0xe8, 0xb4, 0xff, 0xff, 0xff, 0x63,
        0x61, 0x6c, 0x63, 0x2e, 0x65, 0x78, 0x65, 0x58,
        0xe8, 0xae, 0xff, 0xff, 0xff, 0x6f, 0x70, 0x65,
        0x6e, 0x58];

    // credit : https://www.exploit-db.com/exploits/48116
    //let static_shellcode:[u8;195] = [0x89,0xe5,0x83,0xec,0x20,0x31,0xdb,0x64,0x8b,0x5b,0x30,0x8b,0x5b,0xc,0x8b,0x5b,0x1c,0x8b,0x1b,0x8b,0x1b,0x8b,0x43,0x8,0x89,0x45,0xfc,0x8b,0x58,0x3c,0x1,0xc3,0x8b,0x5b,0x78,0x1,0xc3,0x8b,0x7b,0x20,0x1,0xc7,0x89,0x7d,0xf8,0x8b,0x4b,0x24,0x1,0xc1,0x89,0x4d,0xf4,0x8b,0x53,0x1c,0x1,0xc2,0x89,0x55,0xf0,0x8b,0x53,0x14,0x89,0x55,0xec,0xeb,0x32,0x31,0xc0,0x8b,0x55,0xec,0x8b,0x7d,0xf8,0x8b,0x75,0x18,0x31,0xc9,0xfc,0x8b,0x3c,0x87,0x3,0x7d,0xfc,0x66,0x83,0xc1,0x8,0xf3,0xa6,0x74,0x5,0x40,0x39,0xd0,0x72,0xe4,0x8b,0x4d,0xf4,0x8b,0x55,0xf0,0x66,0x8b,0x4,0x41,0x8b,0x4,0x82,0x3,0x45,0xfc,0xc3,0xba,0x78,0x78,0x65,0x63,0xc1,0xea,0x8,0x52,0x68,0x57,0x69,0x6e,0x45,0x89,0x65,0x18,0xe8,0xb8,0xff,0xff,0xff,0x31,0xc9,0x51,0x68,0x2e,0x65,0x78,0x65,0x68,0x63,0x61,0x6c,0x63,0x89,0xe3,0x41,0x51,0x53,0xff,0xd0,0x31,0xc9,0xb9,0x1,0x65,0x73,0x73,0xc1,0xe9,0x8,0x51,0x68,0x50,0x72,0x6f,0x63,0x68,0x45,0x78,0x69,0x74,0x89,0x65,0x18,0xe8,0x87,0xff,0xff,0xff,0x31,0xd2,0x52,0xff,0xd0];


    let shellcode_ptr = static_shellcode.as_ptr();
    let offset_for_alignment = shellcode_ptr.align_offset(align_of::<u64>());
    let aligned_shellcode_ptr = unsafe {shellcode_ptr.add(offset_for_alignment)} ;
    
    
    //doc VirtualAlloc : https://learn.microsoft.com/fr-fr/windows/win32/api/memoryapi/nf-memoryapi-virtualalloc

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn VirtualAlloc( lp_address: *mut std::ffi::c_void, dw_size: usize, fl_allocation_type:u32, fl_protect: u32) -> *mut std::ffi::c_void;
    }
    enum FlAllocationTypes{
        MemCommit, 
        MemReserve,
        MemReset,
        MemResetUndo,
        MemLargePages,
        MemPhysical,
        MemTopDown,
        MemWriteWatch
    }
    impl FlAllocationTypes{
        fn value(&self)->u32{
            match self {
                FlAllocationTypes::MemCommit        => 0x00001000,
                FlAllocationTypes::MemReserve       => 0x00002000,
                FlAllocationTypes::MemReset         => 0x00080000,
                FlAllocationTypes::MemResetUndo     => 0x1000000,
                FlAllocationTypes::MemLargePages    => 0x20000000,
                FlAllocationTypes::MemPhysical      => 0x00400000,
                FlAllocationTypes::MemTopDown       => 0x00100000,
                FlAllocationTypes::MemWriteWatch    => 0x00200000
            }
        }
    }
    
    enum MemoryProtectionConstants{
        PageExecute,
        PageExecuteRead,
        PageExecuteReadwrite,
        PageExecuteWritecopy,
        PageNoaccess,
        PageReadonly,
        PageReadwrite,
        PageWritecopy,
        PageTargetsInvalid,
        PageTargetsNoUpdate
    }
    impl MemoryProtectionConstants {
        fn value(&self)->u32{
            match self {
                MemoryProtectionConstants::PageExecute          => 0x10,
                MemoryProtectionConstants::PageExecuteRead      => 0x20,
                MemoryProtectionConstants::PageExecuteReadwrite => 0x40,
                MemoryProtectionConstants::PageExecuteWritecopy => 0x80,
                MemoryProtectionConstants::PageNoaccess         => 0x01,
                MemoryProtectionConstants::PageReadonly         => 0x02,
                MemoryProtectionConstants::PageReadwrite        => 0x04,
                MemoryProtectionConstants::PageWritecopy        => 0x08,
                MemoryProtectionConstants::PageTargetsInvalid   => 0x40000000,
                MemoryProtectionConstants::PageTargetsNoUpdate  => 0x40000000,
            }
        }
    }

    unsafe{
        let memory: *mut std::ffi::c_void = VirtualAlloc(std::ptr::null_mut(), static_shellcode.len(), FlAllocationTypes::MemCommit.value(), MemoryProtectionConstants::PageExecuteReadwrite.value());
        if !memory.is_null(){            
            println!("Obtained executable memory chunk at {:x?}", memory);
            std::ptr::copy_nonoverlapping(aligned_shellcode_ptr, memory as *mut u8 , static_shellcode.len());
                    
            let shellcode:fn() = std::mem::transmute::<*mut std::ffi::c_void, fn()>(memory);
            shellcode();

        }else{
            println!("VirtualAlloc call failed");
        }
    }    

}
```
***Ne fonctionne pas et je sais pas pourquoi***
```powershell
Obtained executable memory chunk at 0x1cc25c40000
error: process didn't exit successfully: `target\debug\unsafe_01.exe` (exit code: 0xc0000005, STATUS_ACCESS_VIOLATION)
```