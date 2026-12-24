use blueblang::parse_program;
use blueblang::codegen::x86_64;
use blueblang::hir::hir_lowerer::HirLowerer;
use blueblang::hir::hir_type_annotator::HirTypeAnnotator;
use blueblang::mir::mir_lowerer::MirLowerer;

fn generate(source: &str) -> String {
    let ast = parse_program(source).unwrap();
    let mut hir = HirLowerer::new().lower_program(&ast);
    HirTypeAnnotator::new().annotate_program(&mut hir);
    let program = MirLowerer::new().lower_program(hir);
    x86_64::generate(&program).unwrap()
}

#[test]
fn generates_integer_constant_return() {
    let assembly = generate(r#"
        fn answer() -> int {
            ret 26;
        }
    "#);

    let lines: Vec<_> = assembly.lines().map(str::trim).collect();
    assert_eq!(lines, [
        ".intel_syntax noprefix",
        ".text",
        ".globl answer",
        "answer:",
        "mov rax, 26",
        "ret",
    ]);
}

#[test]
fn generates_stack_slots_for_local_values() {
    let assembly = generate(r#"
        fn answer() -> int {
            let first = 2;
            let second = first;
            ret second;
        }
    "#);

    let lines: Vec<_> = assembly.lines().map(str::trim).collect();
    assert_eq!(lines, [
        ".intel_syntax noprefix",
        ".text",
        ".globl answer",
        "answer:",
        "push rbp",
        "mov rbp, rsp",
        "sub rsp, 16",
        "mov rax, 2",
        "mov QWORD PTR [rbp - 8], rax",
        "mov rax, QWORD PTR [rbp - 8]",
        "mov QWORD PTR [rbp - 16], rax",
        "mov rax, QWORD PTR [rbp - 16]",
        "leave",
        "ret",
    ]);
}
