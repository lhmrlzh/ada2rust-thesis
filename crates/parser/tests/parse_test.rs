use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::PathBuf;

#[cfg(unix)]
use std::os::unix::io::AsRawFd;

use parser::parser::Parser;
use parser::node::AstNodeKind;

const EOF_CHAR: char = '\u{001A}';

fn fixture_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("parse")
}

fn output_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("output")
        .join("parse")
}

/// Redirect stdout to a file while executing f
#[cfg(unix)]
fn with_stdout_to<F: FnOnce()>(path: &std::path::Path, f: F) {
    std::io::stdout().flush().ok();
    let file = fs::File::create(path).expect("cannot create output file");
    let saved_fd = unsafe { libc::dup(1) };
    assert!(saved_fd >= 0, "dup failed");
    unsafe { libc::dup2(file.as_raw_fd(), 1) };

    f();

    std::io::stdout().flush().ok();
    unsafe { libc::dup2(saved_fd, 1) };
    unsafe { libc::close(saved_fd) };
}

#[cfg(not(unix))]
fn with_stdout_to<F: FnOnce()>(path: &std::path::Path, f: F) {
    let _ = path;
    f();
}

/// Per-fixture expected node kinds for structural verification.
/// Key: fixture filename prefix → list of AstNodeKind variants that MUST appear in the AST.
fn expected_kinds_for(fixture_name: &str) -> &'static [AstNodeKind] {
    // Infrastructure types excluded (appear in every fixture):
    //   CompilationUnit, CompilationUnitAux, DefiningIdentifier,
    //   HandledSequenceOfStatements, Identifier, IntegerLiteral,
    //   ObjectDeclaration, ProcedureSpecification, SubprogramBody
    match fixture_name {
        "declarations" => &[
            AstNodeKind::AccessFunctionDefinition,
            AstNodeKind::AccessToObjectDefinition,
            AstNodeKind::AttributeReference,
            AstNodeKind::ComponentDeclaration,
            AstNodeKind::ComponentDefinition,
            AstNodeKind::ComponentList,
            AstNodeKind::ConstrainedArrayDefinition,
            AstNodeKind::DiscriminantSpecification,
            AstNodeKind::EnumerationTypeDefinition,
            AstNodeKind::FloatingPointDefinition,
            AstNodeKind::FullTypeDeclaration,
            AstNodeKind::IndexOrDiscriminantConstraint,
            AstNodeKind::ModularTypeDefinition,
            AstNodeKind::OrdinaryFixedPointDefinition,
            AstNodeKind::Range,
            AstNodeKind::RangeConstraint,
            AstNodeKind::RealRangeSpecification,
            AstNodeKind::RecordDefinition,
            AstNodeKind::SignedIntegerTypeDefinition,
            AstNodeKind::SubtypeDeclaration,
            AstNodeKind::SubtypeIndication,
        ],
        "derived_types" => &[
            AstNodeKind::AbstractSubprogramDeclaration,
            AstNodeKind::AccessDefinition,
            AstNodeKind::AccessProcedureDefinition,
            AstNodeKind::Aggregate,
            AstNodeKind::ComponentAssociation,
            AstNodeKind::ComponentDeclaration,
            AstNodeKind::ComponentDefinition,
            AstNodeKind::ComponentList,
            AstNodeKind::DecimalFixedPointDefinition,
            AstNodeKind::DerivedTypeDefinition,
            AstNodeKind::DigitsConstraint,
            AstNodeKind::DiscriminantSpecification,
            AstNodeKind::EnumerationTypeDefinition,
            AstNodeKind::ExtensionAggregate,
            AstNodeKind::FullTypeDeclaration,
            AstNodeKind::IncompleteTypeDeclaration,
            AstNodeKind::IndexOrDiscriminantConstraint,
            AstNodeKind::NumberDeclaration,
            AstNodeKind::PrivateTypeDeclaration,
            AstNodeKind::RecordDefinition,
            AstNodeKind::SubtypeDeclaration,
            AstNodeKind::SubtypeIndication,
            AstNodeKind::UnconstrainedArrayDefinition,
            AstNodeKind::Variant,
            AstNodeKind::VariantPart,
        ],
        "exceptions" => &[
            AstNodeKind::ExceptionDeclaration,
            AstNodeKind::ExceptionHandler,
            AstNodeKind::RaiseStatement,
        ],
        "expressions" => &[
            AstNodeKind::Allocator,
            AstNodeKind::AndThen,
            AstNodeKind::In,
            AstNodeKind::NotIn,
            AstNodeKind::OpAbs,
            AstNodeKind::OpAnd,
            AstNodeKind::OpConcat,
            AstNodeKind::OpDivide,
            AstNodeKind::OpEq,
            AstNodeKind::OpExpon,
            AstNodeKind::OpGe,
            AstNodeKind::OpGt,
            AstNodeKind::OpLe,
            AstNodeKind::OpLt,
            AstNodeKind::OpMinus,
            AstNodeKind::OpMod,
            AstNodeKind::OpMultiply,
            AstNodeKind::OpNe,
            AstNodeKind::OpOr,
            AstNodeKind::OpRem,
            AstNodeKind::OpSubtract,
            AstNodeKind::OpXor,
            AstNodeKind::OrElse,
            AstNodeKind::QualifiedExpression,
        ],
        "expressions_advanced" => &[
            AstNodeKind::Aggregate,
            AstNodeKind::AttributeReference,
            AstNodeKind::ComponentAssociation,
            AstNodeKind::ConstrainedArrayDefinition,
            AstNodeKind::IndexedComponent,
            AstNodeKind::QualifiedExpression,
            AstNodeKind::RecordDefinition,
            AstNodeKind::Slice,
        ],
        "generics" => &[
            AstNodeKind::FormalPrivateTypeDefinition,
            AstNodeKind::FormalSubprogramDeclaration,
            AstNodeKind::FormalTypeDeclaration,
            AstNodeKind::FunctionInstantiation,
            AstNodeKind::GenericAssociation,
            AstNodeKind::GenericPackageDeclaration,
            AstNodeKind::GenericSubprogramDeclaration,
            AstNodeKind::PackageBody,
            AstNodeKind::PackageInstantiation,
            AstNodeKind::PackageSpecification,
        ],
        "generics_advanced" => &[
            AstNodeKind::FormalDerivedTypeDefinition,
            AstNodeKind::FormalDiscreteTypeDefinition,
            AstNodeKind::FormalFloatingPointDefinition,
            AstNodeKind::FormalModularTypeDefinition,
            AstNodeKind::FormalObjectDeclaration,
            AstNodeKind::FormalOrdinaryFixedPointDefinition,
            AstNodeKind::FormalPackageDeclaration,
            AstNodeKind::FormalPrivateTypeDefinition,
            AstNodeKind::FormalSignedIntegerTypeDefinition,
            AstNodeKind::FormalSubprogramDeclaration,
            AstNodeKind::FormalTypeDeclaration,
            AstNodeKind::GenericAssociation,
            AstNodeKind::GenericPackageDeclaration,
            AstNodeKind::GenericSubprogramDeclaration,
            AstNodeKind::PackageBody,
            AstNodeKind::PackageInstantiation,
            AstNodeKind::ProcedureInstantiation,
        ],
        "packages" => &[
            AstNodeKind::PackageBody,
            AstNodeKind::PackageDeclaration,
            AstNodeKind::PackageSpecification,
            AstNodeKind::SelectedComponent,
            AstNodeKind::UsePackageClause,
            AstNodeKind::WithClause,
        ],
        "renaming" => &[
            AstNodeKind::ExceptionRenamingDeclaration,
            AstNodeKind::ObjectRenamingDeclaration,
            AstNodeKind::SubprogramRenamingDeclaration,
            AstNodeKind::UseTypeClause,
        ],
        "representation" => &[
            AstNodeKind::AtClause,
            AstNodeKind::AttributeDefinitionClause,
            AstNodeKind::ComponentClause,
            AstNodeKind::EnumerationRepresentationClause,
            AstNodeKind::RecordDefinition,
            AstNodeKind::RecordRepresentationClause,
        ],
        "asyselect" => &[
            AstNodeKind::AbortablePart,
            AstNodeKind::AsynchronousSelect,
            AstNodeKind::TriggeringAlternative,
        ],
        "pragmas" => &[
            AstNodeKind::Pragma,
            AstNodeKind::PragmaArgumentAssociation,
        ],
        "stubs" => &[
            AstNodeKind::PackageBodyStub,
            AstNodeKind::ProtectedBodyStub,
            AstNodeKind::SubprogramBodyStub,
            AstNodeKind::TaskBodyStub,
        ],
        "statements" => &[
            AstNodeKind::CaseStatement,
            AstNodeKind::CaseStatementAlternative,
            AstNodeKind::ElsifPart,
            AstNodeKind::ExitStatement,
            AstNodeKind::GotoStatement,
            AstNodeKind::IterationScheme,
            AstNodeKind::Label,
            AstNodeKind::LoopParameterSpecification,
            AstNodeKind::LoopStatement,
        ],
        "subprograms" => &[
            AstNodeKind::FunctionSpecification,
            AstNodeKind::ParameterSpecification,
            AstNodeKind::ProcedureCallStatement,
        ],
        "task_advanced" => &[
            AstNodeKind::AbortStatement,
            AstNodeKind::AcceptAlternative,
            AstNodeKind::AcceptStatement,
            AstNodeKind::ConditionalEntryCall,
            AstNodeKind::DelayAlternative,
            AstNodeKind::EntryBody,
            AstNodeKind::EntryBodyFormalPart,
            AstNodeKind::EntryCallAlternative,
            AstNodeKind::EntryDeclaration,
            AstNodeKind::ProtectedBody,
            AstNodeKind::ProtectedDefinition,
            AstNodeKind::RequeueStatement,
            AstNodeKind::SelectiveAccept,
            AstNodeKind::SingleProtectedDeclaration,
            AstNodeKind::SingleTaskDeclaration,
            AstNodeKind::TaskBody,
            AstNodeKind::TaskDefinition,
            AstNodeKind::TerminateAlternative,
            AstNodeKind::TimedEntryCall,
        ],
        "tasks" => &[
            AstNodeKind::AcceptAlternative,
            AstNodeKind::AcceptStatement,
            AstNodeKind::DelayRelativeStatement,
            AstNodeKind::DelayUntilStatement,
            AstNodeKind::EntryDeclaration,
            AstNodeKind::ProtectedBody,
            AstNodeKind::ProtectedDefinition,
            AstNodeKind::SelectiveAccept,
            AstNodeKind::SingleProtectedDeclaration,
            AstNodeKind::SingleTaskDeclaration,
            AstNodeKind::TaskBody,
            AstNodeKind::TaskDefinition,
            AstNodeKind::TaskTypeDeclaration,
            AstNodeKind::TerminateAlternative,
        ],
        _ => &[],
    }
}

/// Walk the AST and return (is_valid, issues, node_counts).
fn verify_ast(parser: &Parser, root: parser::mem::NodeId) -> (bool, Vec<String>, HashMap<AstNodeKind, usize>) {
    let mut issues = Vec::new();

    // 1. Check root is valid
    if root.is_error() {
        issues.push("Root is ERROR — parse failed completely".into());
        return (false, issues, HashMap::new());
    }
    if root.is_empty() {
        issues.push("Root is EMPTY — nothing parsed".into());
        return (false, issues, HashMap::new());
    }

    // 2. Check root is CompilationUnit
    let root_kind = match parser.get_node(root) {
        Some(n) => AstNodeKind::from(n),
        None => {
            issues.push(format!("Root NodeId {:?} not found in node table", root));
            return (false, issues, HashMap::new());
        }
    };

    if root_kind != AstNodeKind::CompilationUnit {
        issues.push(format!(
            "Root is {:?}, expected CompilationUnit",
            root_kind
        ));
    }

    // 3. Walk tree, verifying all NodeIds and collecting statistics
    let mut visited = std::collections::HashSet::new();
    let mut pending = vec![root];
    let mut node_counts: HashMap<AstNodeKind, usize> = HashMap::new();
    let mut node_count = 0usize;
    let max_nodes = 500_000; // safety limit

    while let Some(id) = pending.pop() {
        if id.is_empty() || id.is_error() {
            continue;
        }
        if visited.contains(&id) {
            continue; // shared subtree, not a cycle error
        }
        visited.insert(id);

        node_count += 1;
        if node_count > max_nodes {
            issues.push(format!("Exceeded max node count ({max_nodes}), possible infinite loop"));
            break;
        }

        match parser.get_node(id) {
            Some(node) => {
                let kind = AstNodeKind::from(node);
                *node_counts.entry(kind).or_default() += 1;

                for child in node.child_ids() {
                    if child.is_valid() {
                        pending.push(child);
                    }
                }
            }
            None => {
                issues.push(format!("Invalid NodeId {:?} referenced in tree", id));
            }
        }
    }

    let valid = issues.is_empty();
    (valid, issues, node_counts)
}

/// Parse and verify a single .adb fixture, writing results to output/parse/<name>.txt
fn parse_and_verify_file(path: &PathBuf) {
    let source = fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("cannot read {:?}: {}", path, e));

    let mut chars: Vec<char> = source.chars().collect();
    chars.push(EOF_CHAR);

    let mut parser = Parser::new();
    parser.init(chars);
    parser.scan();
    let root = parser.compilation_unit();

    let display_name = path
        .file_stem()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown");

    let (valid, issues, node_counts) = verify_ast(&parser, root);

    // Check expected kinds
    let expected = expected_kinds_for(display_name);
    let mut missing_kinds: Vec<&AstNodeKind> = Vec::new();
    for ek in expected {
        if !node_counts.contains_key(ek) {
            missing_kinds.push(ek);
        }
    }

    let output_path = output_root().join(format!("{}.txt", display_name));
    fs::create_dir_all(output_root()).expect("cannot create output directory");

    let mut output = Vec::new();
    {
        use std::io::Write;
        writeln!(&mut output, "\n========== {} ==========", display_name).unwrap();
        writeln!(&mut output, "Source: {}", path.display()).unwrap();
        writeln!(&mut output).unwrap();

        // Verification summary
        writeln!(&mut output, "--- Verification ---").unwrap();
        if valid && missing_kinds.is_empty() {
            writeln!(&mut output, "PASS: AST structure verified").unwrap();
        } else {
            if !valid {
                writeln!(&mut output, "FAIL: AST consistency issues found:").unwrap();
                for issue in &issues {
                    writeln!(&mut output, "  - {}", issue).unwrap();
                }
            }
            if !missing_kinds.is_empty() {
                writeln!(&mut output, "FAIL: Expected node kinds missing:").unwrap();
                for mk in &missing_kinds {
                    writeln!(&mut output, "  - {:?}", mk).unwrap();
                }
            }
        }
        writeln!(&mut output).unwrap();

        // Node kind statistics (top 30)
        writeln!(&mut output, "--- AST Node Counts ({} nodes, {} unique kinds) ---",
            node_counts.values().sum::<usize>(),
            node_counts.len()).unwrap();
        let mut counts: Vec<_> = node_counts.iter().collect();
        counts.sort_by(|a, b| b.1.cmp(a.1));
        for (kind, count) in counts.iter().take(30) {
            writeln!(&mut output, "  {:>5}  {:?}", count, kind).unwrap();
        }
        writeln!(&mut output).unwrap();

        // AST dump
        writeln!(&mut output, "--- AST Dump ---").unwrap();
        if root.is_error_or_empty() {
            writeln!(&mut output, "[ERROR] parse failed, root= {:?}", root).unwrap();
        } else {
            parser.dump_node_to(&mut output, root);
        }
        writeln!(&mut output, "================================\n").unwrap();
    }
    fs::write(&output_path, output).expect("cannot write output file");

    // Print verification result to test stdout
    let status = if valid && missing_kinds.is_empty() { "PASS" } else { "FAIL" };
    let expected_count = expected.len();
    let found_count = expected_count - missing_kinds.len();
    eprintln!(
        "  [{status}] {display_name}: {found_count}/{expected_count} expected kinds found, {} nodes, {} kinds",
        node_counts.values().sum::<usize>(),
        node_counts.len()
    );
    if !missing_kinds.is_empty() {
        eprintln!("    Missing: {:?}", missing_kinds);
    }
}

/// Collect all .adb files from fixtures/parse/
fn collect_fixtures(root: &PathBuf) -> Vec<PathBuf> {
    if !root.exists() {
        return Vec::new();
    }

    let mut files: Vec<PathBuf> = fs::read_dir(root)
        .expect("cannot read fixture directory")
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "adb"))
        .collect();

    files.sort();
    files
}

#[test]
fn test_parse_fixtures() {
    let fixtures = collect_fixtures(&fixture_root());

    if fixtures.is_empty() {
        eprintln!(
            "parse: no .adb fixtures found in {}",
            fixture_root().display()
        );
        return;
    }

    eprintln!(
        "parse: {} fixture(s) in {}",
        fixtures.len(),
        fixture_root().display()
    );

    let mut failures: Vec<String> = Vec::new();
    for fixture in &fixtures {
        parse_and_verify_file(fixture);
    }

    if !failures.is_empty() {
        panic!("{} fixture(s) failed verification:\n{}", failures.len(), failures.join("\n"));
    }
}
