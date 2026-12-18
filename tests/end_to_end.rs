use razorforge::format;
use std::{
    fs,
    io::Write,
    process::{Command, Stdio},
};
use tempfile::tempdir;

fn stable(name: &str, input: &str) -> String {
    let dir = tempdir().unwrap();
    let path = dir.path().join(name);
    let output = format(&path, input, None).unwrap();
    assert_eq!(format(&path, &output, None).unwrap(), output, "{name}");
    output
}

#[test]
fn web_defaults() {
    assert!(!stable("test.js", "if(x) returnValue();").contains('{'));
    for (name, input, expected) in [
        (
            "test.js",
            "const hello=x=>'Hello '+x",
            r#"const hello = (x) => "Hello " + x;"#,
        ),
        ("test.ts", "let x:number=1", "let x: number = 1;"),
        ("test.json", r#"{"a":1}"#, r#"{ "a": 1 }"#),
        ("test.css", ".x{color:red}", ".x {\n  color: red;\n}"),
        (
            "test.html",
            "<script>const a=1;</script>",
            "<script>\n  const a = 1;\n</script>",
        ),
    ] {
        assert_eq!(stable(name, input), format!("{expected}\n"), "{name}");
    }
}

#[test]
fn xml_data_and_attributes() {
    let text = r#"<?xml version="1.0"?><Project Sdk="Microsoft.NET.Sdk"><ItemGroup><PackageReference Include="A" Version="1"/></ItemGroup><Name>a &amp; <B/> b</Name><Doc xml:space="preserve">  <X/> </Doc></Project>"#;
    let out = stable("App.csproj", text);
    assert!(out.contains("\n  <ItemGroup>\n    <PackageReference"));
    assert!(out.contains("a &amp; <B/> b"));
    assert!(out.contains("  <X/> "));
    assert_eq!(
        stable(
            "App.xml",
            "<?xml-stylesheet type='text/xsl' href='a.xsl'?><Doc/>"
        ),
        "<?xml-stylesheet type='text/xsl' href='a.xsl'?>\n<Doc />\n"
    );
    assert!(stable("App.resx", "<A><![CDATA[  <x/> ]]></A>").contains("<![CDATA[  <x/> ]]>"));
}

#[test]
fn wrap_both_languages() {
    let call = "userService.CreateUser(firstName, lastName, emailAddress, phoneNumber, postalAddress, preferredLanguage);";
    let method = format!("void Save(){{{call}}}");
    let tag = r#"<button class="primary-button" title="Save changes to your profile" disabled="@isSaving" @onclick="Save">Save</button>"#;
    let component = stable("Test.razor", &format!("{tag}\n@code {{ {method} }}"));
    assert!(component.contains("<button\n    class="), "{component}");
    let class = stable("Test.cs", &format!("class Foo {{ {method} }}"));
    assert!(class.contains("CreateUser(\n            firstName,"));
    assert!(component.ends_with(&class["class Foo".len()..]));
}

#[test]
fn editorconfig_stdin_and_no_overwrite() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::create_dir(root.join("src")).unwrap();
    fs::write(
        root.join(".editorconfig"),
        "root=true\n[*.{cs,razor}]\nindent_size=2\nend_of_line=crlf\n",
    )
    .unwrap();
    fs::write(
        root.join("src/.editorconfig"),
        "[*.cs]\ncsharp_new_line_before_open_brace=none\ninsert_final_newline=false\n",
    )
    .unwrap();
    let name = "src/Space Name.cs";
    fs::write(root.join(name), "class Invalid{").unwrap();
    let format_buffer = || {
        let mut child = Command::new(env!("CARGO_BIN_EXE_razorforge"))
            .current_dir(root)
            .args(["--stdin-filepath", name])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(b"class Demo{int x;}")
            .unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success());
        out.stdout
    };
    assert_eq!(format_buffer(), b"class Demo {\r\n  int x;\r\n}");
    fs::write(root.join(".razorforgeignore"), "/src/*.cs\n").unwrap();
    assert_eq!(format_buffer(), b"class Demo{int x;}");
    assert!(
        Command::new(env!("CARGO_BIN_EXE_razorforge"))
            .current_dir(root)
            .args(["--write", name])
            .status()
            .unwrap()
            .success()
    );
    fs::write(root.join("src/.razorforgeignore"), "!Space Name.cs\n").unwrap();
    assert_eq!(format_buffer(), b"class Demo {\r\n  int x;\r\n}");
    let error = Command::new(env!("CARGO_BIN_EXE_razorforge"))
        .current_dir(root)
        .args(["--write", name])
        .output()
        .unwrap();
    assert_eq!(error.status.code(), Some(2));
    assert_eq!(
        fs::read_to_string(root.join(name)).unwrap(),
        "class Invalid{"
    );
}

#[test]
fn explicit_paths_respect_razorforgeignore() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::create_dir(root.join("Snapshots")).unwrap();
    fs::write(root.join(".razorforgeignore"), "Snapshots/\n/skip.cs\n").unwrap();
    let source = b"class C{int x;}";
    for path in ["Snapshots/Test.cs", "skip.cs", "keep.cs"] {
        fs::write(root.join(path), source).unwrap();
    }
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_razorforge"))
            .current_dir(root)
            .args(args)
            .output()
            .unwrap()
    };
    let listed = run(&["list-files", "Snapshots", "skip.cs", "keep.cs"]);
    assert!(listed.status.success());
    assert_eq!(listed.stdout, b"keep.cs\n");
    assert_eq!(run(&["skip.cs"]).stdout, source);
    fs::write(root.join("skip.cs"), [0xff]).unwrap();
    for mode in ["list-files", "check", "diff", "format"] {
        let out = run(&[mode, "Snapshots", "skip.cs"]);
        assert!(out.status.success(), "{mode}: {out:?}");
        assert!(out.stdout.is_empty());
    }
    assert_eq!(fs::read(root.join("Snapshots/Test.cs")).unwrap(), source);
    assert_eq!(fs::read(root.join("skip.cs")).unwrap(), [0xff]);
}

#[test]
fn cli_ci_contract() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join(".razorforgeignore"), "skip.cs\n").unwrap();
    for file in ["skip.cs", "Auto.g.cs", "ok.cs"] {
        fs::write(root.join(file), "class C{int x;}").unwrap();
    }
    let run = |mode| {
        Command::new(env!("CARGO_BIN_EXE_razorforge"))
            .current_dir(root)
            .args([mode, "."])
            .output()
            .unwrap()
    };
    let checked = run("--check");
    assert_eq!(checked.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(checked.stdout).unwrap().lines().count(),
        1
    );
    assert!(
        String::from_utf8(run("--diff").stdout)
            .unwrap()
            .contains("+class C")
    );
    assert_eq!(
        fs::read_to_string(root.join("ok.cs")).unwrap(),
        "class C{int x;}"
    );
    assert!(run("--write").status.success());
    assert!(run("--check").status.success());
    assert_eq!(
        fs::read_to_string(root.join("skip.cs")).unwrap(),
        "class C{int x;}"
    );
}

#[test]
fn editorconfig_csharp_spacing() {
    let dir = tempdir().unwrap();
    fs::write(
        dir.path().join(".editorconfig"),
        "root = true
[*.cs]
csharp_space_before_comma = true
csharp_space_after_cast = true
csharp_space_between_method_call_name_and_opening_parenthesis = true
csharp_space_between_method_declaration_name_and_open_parenthesis = true
csharp_space_between_method_call_parameter_list_parentheses = true
csharp_space_between_method_declaration_parameter_list_parentheses = true
csharp_space_between_square_brackets = true
csharp_new_line_before_catch = false
csharp_new_line_before_finally = false
",
    )
    .unwrap();
    let output = format(
        &dir.path().join("Demo.cs"),
        "class C{void Go(int n){try{F((int)x,a[n]);} catch{} finally{}}}",
        None,
    )
    .unwrap();
    for token in [
        "Go ( int n )",
        "F ( (int) x , a[ n ] )",
        "} catch",
        "} finally",
    ] {
        assert!(output.contains(token), "{output}");
    }
}

#[test]
fn cli_commands() {
    let dir = tempdir().unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_razorforge"))
            .current_dir(dir.path())
            .args(args)
            .output()
            .unwrap()
    };
    let config = dir.path().join(".editorconfig");
    assert!(run(&["init"]).status.success());
    fs::write(&config, "root=true\n[*.cs]\nmax_line_length=62\n").unwrap();
    assert_eq!(run(&["init"]).status.code(), Some(2));
    let options = run(&["print-config", "Test.cs"]);
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&options.stdout).unwrap()["options"]["width"],
        62
    );
    let path = dir.path().join("Test.cs");
    fs::write(&path, "class C{int x;}").unwrap();
    assert!(run(&["list-files"]).stdout.ends_with(b"Test.cs\n"));
    let quiet = run(&["check", "--quiet"]);
    assert!(quiet.stdout.is_empty());
    assert_eq!(quiet.status.code(), Some(1));
    assert_eq!(run(&["fmt", "--check", "."]).status.code(), Some(1));
    assert_eq!(run(&["diff"]).status.code(), Some(1));
    assert_eq!(fs::read_to_string(&path).unwrap(), "class C{int x;}");
    assert!(run(&["format", "."]).status.success());
    assert!(run(&["check"]).status.success());
    assert!(!run(&["completions", "bash"]).stdout.is_empty());
    assert_eq!(run(&["version"]).stdout, run(&["--version"]).stdout);
}

#[test]
fn dotnet_web_project_scope() {
    for name in [
        "App.jsx",
        "App.tsx",
        "Main.xaml",
        "Main.axaml",
        "App.fsproj",
        "App.vbproj",
        "Legacy.sln",
    ] {
        assert!(!razorforge::supported(std::path::Path::new(name)), "{name}");
    }
    for name in [
        "Example.slnf",
        "manifest.webmanifest",
        "dotnet-tools.json",
        "global.json",
        "launchSettings.json",
        "appsettings.Development.json",
    ] {
        assert_eq!(stable(name, r#"{"key":1}"#), "{ \"key\": 1 }\n");
    }
    assert!(stable("appsettings.json", "{\n// example\n\"key\":1}").contains("// example"));
    for name in [
        "Directory.Build.props",
        "Directory.Build.targets",
        "Directory.Packages.props",
        "NuGet.Config",
        "Web.config",
        "Test.runsettings",
        "Project.slnx",
        "docker-compose.dcproj",
        "Analysis.ruleset",
        "Deploy.pubxml",
    ] {
        assert_eq!(
            stable(name, "<Project><X/></Project>"),
            "<Project>\n  <X />\n</Project>\n"
        );
    }
    assert_eq!(
        stable("Grid.razor.js", "const id=x=>x"),
        "const id = (x) => x;\n"
    );
    assert_eq!(
        stable("Grid.razor.css", "a{color:red}"),
        "a {\n  color: red;\n}\n"
    );
}

#[test]
fn yaml_preserves_workflows_and_compose_values() {
    let ci = stable(
        "ci.yml",
        "on: [push,pull_request]\njobs:\n    build:\n        steps:\n          - run: |\n              dotnet build\n              echo \"${{ github.ref }}\"  \n",
    );
    assert_eq!(
        ci,
        "on: [push, pull_request]\njobs:\n  build:\n    steps:\n      - run: |\n          dotnet build\n          echo \"${{ github.ref }}\"  \n"
    );
    let compose = stable(
        "compose.yaml",
        "x-base: &base\n    restart:   always\nservices:\n    api:\n        <<: *base\n        image:   \"api:${TAG:-latest}\" # app\n",
    );
    assert_eq!(
        compose,
        "x-base: &base\n  restart: always\nservices:\n  api:\n    <<: *base\n    image: \"api:${TAG:-latest}\" # app\n"
    );
    for script in [
        "run: |\n  echo hi",
        "run: |+\n  echo hi\n\n\n",
        "run: >-\n  dotnet\n  test\n",
    ] {
        assert_eq!(stable("ci.yaml", script), script);
    }
    assert_eq!(
        stable("both.yml", "---\nx:   yes\n---\nx:   'no'"),
        "---\nx: yes\n---\nx: \"no\"\n"
    );
}

#[test]
fn yaml_discovery_settings_and_no_overwrite() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let workflow = root.join(".github/workflows");
    fs::create_dir_all(&workflow).unwrap();
    fs::write(
        root.join(".editorconfig"),
        "root=true\n[*.yml]\nindent_style=tab\nindent_size=4\nend_of_line=crlf\n",
    )
    .unwrap();
    fs::write(root.join(".razorforgeignore"), "ignored.yml\n").unwrap();
    for file in [
        ".github/workflows/build.yml",
        ".github/workflows/ignored.yml",
        ".private.yml",
        ".gitlab-ci.yml",
    ] {
        fs::write(root.join(file), "jobs:\n  build:   true").unwrap();
    }
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_razorforge"))
            .current_dir(root)
            .args(["format", "."])
            .output()
            .unwrap()
    };
    assert!(run().status.success());
    for name in [".github/workflows/build.yml", ".gitlab-ci.yml"] {
        assert_eq!(
            fs::read_to_string(root.join(name)).unwrap(),
            "jobs:\r\n    build: true\r\n"
        );
    }
    for name in [".github/workflows/ignored.yml", ".private.yml"] {
        assert_eq!(
            fs::read_to_string(root.join(name)).unwrap(),
            "jobs:\n  build:   true"
        );
    }
    let broken = root.join("broken.yaml");
    fs::write(&broken, "key: [broken").unwrap();
    assert_eq!(run().status.code(), Some(2));
    assert_eq!(fs::read_to_string(broken).unwrap(), "key: [broken");
}

#[test]
fn layout_presets_work_in_both_languages() {
    for (preset, expected) in [
        ("openai", "\n{\n    void Go()"),
        ("anthropic", "\r\n{\r\n    void Go()"),
        ("aws-lambda", "\r\n{\r\n    void Go()"),
        ("unity-graphics", "\n{\n    void Go()"),
        ("jetbrains-fsharp", "\n{\n  void Go()"),
        ("maui", "\n{\n\tvoid Go()"),
        (
            "google",
            " {\n  void Go() {\n    if (ok) {\n      Run();\n    } else {",
        ),
        (
            "microsoft",
            "\n{\n    void Go()\n    {\n        if (ok)\n        {\n            Run();\n        }\n        else\n        {",
        ),
    ] {
        let dir = tempdir().unwrap();
        let init = || {
            Command::new(env!("CARGO_BIN_EXE_razorforge"))
                .current_dir(dir.path())
                .args(["init", "--preset", preset])
                .output()
                .unwrap()
        };
        assert!(init().status.success());
        assert!(!init().status.success());
        for (path, head) in [("A.cs", "class A"), ("A.razor", "@code")] {
            let code = format!("{head}{{void Go(){{if(ok){{Run();}}else{{Stop();}}}}}}");
            let out = format(&dir.path().join(path), &code, None).unwrap();
            assert!(out.starts_with(&format!("{head}{expected}")), "{out}");
        }
    }
}

#[test]
fn sort_named_bindings_without_reordering_modules() {
    let dir = tempdir().unwrap();
    let code = "import { z, a } from \"z\";\nimport \"setup\";\nimport { d, b } from \"a\";\nexport { z, a };\n";
    assert_eq!(stable("main.js", code), code);
    fs::write(
        dir.path().join(".editorconfig"),
        "root=true\n[*.{ts,js}]\nrazorforge_sort_named_imports_exports=true\n",
    )
    .unwrap();
    for file in ["main.ts", "main.js"] {
        let result = format(&dir.path().join(file), code, None).unwrap();
        assert_eq!(
            result,
            "import { a, z } from \"z\";\nimport \"setup\";\nimport { b, d } from \"a\";\nexport { a, z };\n"
        );
    }
}

#[test]
fn large_project_regressions() {
    let declarations = stable("App.cs", "class App{enum Mode{A};class Inner{};};");
    assert_eq!(declarations.matches("};").count(), 3);
    let code = stable(
        "Button.cs",
        "class Button{bool Test(){return ButtonGroup!=null&&ButtonGroup.FullWidth&&ButtonGroup.NoOtherButtonIsStretched();}}",
    );
    assert!(
        code.contains("ButtonGroup != null\n            &&"),
        "{code}"
    );
    assert_eq!(
        stable(
            "Alert.razor",
            "<main><div>\n   @ChildContent\n </div></main>"
        ),
        "<main>\n    <div>\n        @ChildContent\n    </div>\n</main>\n"
    );
    stable(
        "Page.cshtml",
        "<style>\n    /* first\n        second */\n    p{color:red}\n</style>",
    );
}

#[test]
fn mixed_razor_keeps_literals_and_formats_recoverable_regions() {
    let source = r#"@using Example;
<div><Widget @onclick=@(() => Save("a  b")) Value=1/></div>
@code { void Save(string value){ Log(value); } }"#;
    let out = stable("Page.razor", source);
    assert!(out.contains(r#"@onclick=@(() => Save("a  b"))"#), "{out}");
    assert!(
        out.contains("    <Widget") && out.contains("        Log(value);"),
        "{out}"
    );
    let out = stable(
        "List.cshtml",
        "@model (int Id, string Name)\n<div><p>@Model.Name</p></div>",
    );
    assert!(out.contains("\n    <p>@Model.Name</p>"));
    let fragment = r#"@code { RenderFragment Body => @<div>It's @Name</div>; }"#;
    let out = stable(
        "Card.razor",
        &format!("@using Foo;\n<div><p>Text</p></div>\n{fragment}"),
    );
    assert!(out.contains(fragment) && out.contains("\n    <p>Text</p>"));
    for input in [
        "@using Foo;\n<div></p>",
        "@{ <span> }\n</span>",
        "@code { void Bad( }",
    ] {
        assert!(
            format("Page.razor".as_ref(), input, None).is_err(),
            "{input}"
        );
    }
}

#[test]
fn utf16_disk_format_preserves_endianness_and_rejects_bad_units() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("Page.razor");
    let run = |cmd: &str| {
        Command::new(env!("CARGO_BIN_EXE_razorforge"))
            .arg(cmd)
            .arg(&path)
            .output()
            .unwrap()
            .status
            .code()
    };
    for encode in [u16::to_le_bytes as fn(u16) -> [u8; 2], u16::to_be_bytes] {
        let bytes = |s: &str| s.encode_utf16().flat_map(encode).collect::<Vec<_>>();
        fs::write(&path, bytes("\u{feff}<div><p>☃️🚀</p></div>")).unwrap();
        assert_eq!(run("format"), Some(0));
        assert_eq!(
            fs::read(&path).unwrap(),
            bytes("\u{feff}<div>\n    <p>☃️🚀</p>\n</div>\n")
        );
        assert_eq!(run("check"), Some(0));
    }
    for broken in [&[255u8, 254, 1][..], &[255, 254, 0, 216]] {
        fs::write(&path, broken).unwrap();
        assert_eq!(run("format"), Some(2));
        assert_eq!(fs::read(&path).unwrap(), broken);
    }
}

#[test]
fn web_config_comments_and_css_escapes() {
    assert!(stable("test.recipe.json", "{\n// keep\n\"name\":1,\n}").contains("// keep"));
    for bad in ["{bad:1}", "{\"x\":1 \"y\":2}", "[1,"] {
        assert!(format("invalid.json".as_ref(), bad, None).is_err());
    }
    for input in [
        r"@media screen and (min-width: 0 \0){p{color:red}}",
        "@@media print{p{color:red}}",
    ] {
        let result = stable("theme.css", input);
        assert!(
            result.contains("color: red")
                && result.contains(if input.starts_with("@@") {
                    "@@media"
                } else {
                    r"0 \0"
                })
        );
    }
}

#[test]
fn conditional_templates_keep_branch_boundaries_and_validate_every_view() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let json = root.join("launchSettings.json");
    let router = root.join("Routes.razor");
    let input = r#"{
"profiles":{
//#if (Http)
"http":{
"url":"http://localhost"
//#if (Https)
},
//#else
}
//#endif
//#endif
//#if (Https)
"https":{}
 //#endif
}
}"#;
    assert!(format(&json, input, None).is_err());
    fs::create_dir(root.join(".template.config")).unwrap();
    fs::write(root.join(".template.config/template.json"), "{}").unwrap();
    let out = format(&json, input, None).unwrap();
    assert!(out.contains("      \"url\": \"http://localhost\""));
    assert!(out.contains("//#if (Https)\n    },\n//#else\n    }"));
    assert_eq!(format(&json, &out, None).unwrap(), out);
    for broken in [
        input.replace("\"https\":{}", "\"https\":"),
        input.replace("//#else\n", "//#else\n//#else\n"),
        input.replace("//#endif", ""),
    ] {
        assert!(format(&json, &broken, None).is_err());
    }
    let raw =
        "{\n////#if (Auth)\n///*\nHelp text.\n//*/\n//  \"x\":1,\n////#endif\n\"key\":true\n}";
    let out = format(&json, raw, None).unwrap();
    assert!(out.contains("///*\nHelp text.\n//*/\n//  \"x\":1,"));
    assert!(out.contains("  \"key\": true"));
    let input = "@*#if (Auth)\n<Router AppAssembly=\"a\" NotFoundPage=\"b\">\n##else\n<Router AppAssembly=\"c\">\n##endif*@\n<Found />\n</Router>";
    let out = format(&router, input, Some(32)).unwrap();
    assert!(out.contains("<Router\n    AppAssembly=\"a\""));
    assert!(out.contains("##endif*@\n    <Found />\n</Router>"));
    assert_eq!(format(&router, &out, Some(32)).unwrap(), out);
    assert!(
        format(
            &router,
            &input.replace("<Router AppAssembly=\"c\">", "<Bad>"),
            None
        )
        .is_err()
    );
}

#[test]
fn disabled_simple_csharp_branch_is_preserved() {
    let disabled = "#if OPTIONAL_FEATURE\n    void Test() { Call(; }\n#endif";
    let out = stable(
        "Feature.cs",
        &format!("class C {{\n{disabled}\nvoid Run(){{Go();}}\n}}"),
    );
    assert!(out.contains(disabled));
    assert!(out.contains("        Go();"));
    for input in [
        format!("#define OPTIONAL_FEATURE\n{disabled}"),
        disabled.replace("OPTIONAL_FEATURE", "true"),
        format!("{disabled}\nclass Bad{{"),
        disabled.replace("#endif", ""),
    ] {
        assert!(format("Bad.cs".as_ref(), &input, None).is_err());
    }
}

#[test]
fn preserve_non_source_files_without_bypassing_syntax_errors() {
    for (name, data) in [
        ("Args.config", "-Foo one\r\n-Bar \"two words\""),
        ("Empty.config", ""),
        (
            "Snapshot.Encoded.html",
            "<p>  HtmlEncode[[<not-a-tag>]]  </p>",
        ),
    ] {
        assert_eq!(stable(name, data), data);
    }
    assert!(format("Bad.config".as_ref(), "<open>", None).is_err());
    assert!(format("Bad.Encoded.html".as_ref(), "<open>", None).is_err());
    assert!(format("Page.cshtml".as_ref(), "@{\n<span>\n}\n</span>", None).is_err());
    assert!(format("Root.cs".as_ref(), "class C;\n}", None).is_err());
}

#[test]
fn inline_ignore_preserves_csharp_nodes_and_ranges() {
    let source = r#"// csharpier-ignore - copied verbatim
class Raw   { int    x; }
class Demo{
// razorforge-ignore
[Attr] void  Keep( int a ){F( a );}
void Run(){
// csharpier-ignore
if(x==1){Q(  2 );}else{R();}
var o=new Demo{
// csharpier-ignore-start -- aligned columns
    A    = 1,
    Long = 2,
// csharpier-ignore-end
B=3};
// razorforge-ignore-start
// razorforge-ignore-start
Nested(  );
// razorforge-ignore-end
X(   1 );  Y(  2 );
// razorforge-ignore-end - resume
Z(  3 );
}}"#;
    let out = stable("Demo.cs", source);
    for preserved in [
        "class Raw   { int    x; }",
        "[Attr] void  Keep( int a ){F( a );}",
        "if(x==1){Q(  2 );}else{R();}",
        "    A    = 1,\n    Long = 2,",
        "X(   1 );  Y(  2 );",
    ] {
        assert!(out.contains(preserved), "{out}");
    }
    for formatted in ["class Demo\n{", "void Run()", "B = 3", "Z(3);"] {
        assert!(out.contains(formatted), "{out}");
    }
    let out = stable(
        "Demo.razor",
        "@code {\n// razorforge-ignore\nint  a=1; int b=2;}",
    );
    assert!(out.contains("int  a=1;\n    int b = 2;"), "{out}");
}

#[test]
fn inline_ignore_preserves_xml_elements_and_ranges() {
    let source = r#"<Project><!-- csharpier-ignore - hand formatted -->
<Target   Name="X"><Task    /></Target><ItemGroup>
<!-- razorforge-ignore-start -->
<A   />  <B   />
<!-- razorforge-ignore-end --><C   /></ItemGroup></Project>"#;
    let out = stable("App.csproj", source);
    assert!(out.contains(r#"<Target   Name="X"><Task    /></Target>"#));
    assert!(out.contains("<A   />  <B   />"));
    assert!(out.contains("\n    <C />\n"));
}

#[test]
fn inline_ignore_preserves_razor_markup() {
    let component = r#"<Widget   Value = "@(a+b)"><span   id = "k">@(x+y)</span></Widget>"#;
    let source = format!(
        "@if(ok){{@* razorforge-ignore - preserve layout *@\n{component}<Next   Value = \"@(a+b)\"/>}}"
    );
    let out = stable("Page.razor", &source);
    assert!(out.contains(component), "{out}");
    assert!(
        out.contains("@if (ok)") && out.contains(r#"<Next Value="@(a + b)" />"#),
        "{out}"
    );

    for (start, end) in [
        ("razorforge-ignore-start", "razorforge-ignore-end"),
        ("@formatter:off", "@formatter:on"),
    ] {
        let range = format!("@* {start} *@\n  <i   id = \"a\">@(x+y)</i>  <b>two</b>\n@* {end} *@");
        let out = stable(
            "Page.cshtml",
            &format!("<div>{range}<p   id = \"b\">@(x+y)</p></div>"),
        );
        assert!(out.contains(&range), "{out}");
        assert!(out.contains(r#"<p id="b">@(x + y)</p>"#), "{out}");
    }
}

#[test]
fn inline_ignore_only_matches_directives_and_keeps_validation() {
    let out = stable(
        "Demo.cs",
        r#"var s="// csharpier-ignore";
var a=1;
// razorforge-ignore this is prose
var b=2;
/* // razorforge-ignore */
var c=3;"#,
    );
    assert!(out.contains("a = 1;") && out.contains("b = 2;") && out.contains("c = 3;"));
    let markup = stable(
        "Page.razor",
        "<!-- @* razorforge-ignore *@ -->@* razorforge-ignore in prose *@<Widget    />",
    );
    assert!(markup.ends_with("<Widget />\n"), "{markup}");
    let dir = tempdir().unwrap();
    for (name, source) in [
        ("Demo.cs", "// razorforge-ignore-start\nint x=1;"),
        ("Demo.cs", "// csharpier-ignore\nclass Broken{"),
        ("App.xml", "<R><!-- csharpier-ignore-end --></R>"),
        ("App.xml", "<R><!-- razorforge-ignore --><Bad></R>"),
        ("Page.razor", "@* razorforge-ignore *@<div><b></i></div>"),
        (
            "Page.cshtml",
            "<div>@* razorforge-ignore-start *@</div>@* razorforge-ignore-end *@",
        ),
        ("Page.razor", "@* razorforge-ignore-end *@"),
    ] {
        assert!(
            format(&dir.path().join(name), source, None).is_err(),
            "{source}"
        );
    }
}
