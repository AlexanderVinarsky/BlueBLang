use blueblang::parse_program;
use blueblang::hir::hir_lowerer::HirLowerer;
use blueblang::hir::hir_type_annotator::HirTypeAnnotator;
use blueblang::mir::mir_lowerer::MirLowerer;

fn main() {
    println!("Welcome to BlueBLang!");

    let source = "fn main() -> int { let value = 1 + 2; ret value; }";
    let ast = parse_program(source).unwrap();
    let mut hir = HirLowerer::new().lower_program(&ast);
    HirTypeAnnotator::new().annotate_program(&mut hir);
    let mir = MirLowerer::new().lower_program(hir);

    println!("Source:\n{source}\n");
    println!("MIR:\n{mir:#?}");
}
