using Microsoft.AspNetCore.Razor.Language;
using Microsoft.CodeAnalysis.CSharp;
using Microsoft.CodeAnalysis;

var engine = RazorProjectEngine.Create(
    RazorConfiguration.Default,
    RazorProjectFileSystem.Create(Directory.GetCurrentDirectory())
);
var method = typeof(RazorCodeDocument).GetMethod(
    "GetCSharpDocument",
    System.Reflection.BindingFlags.NonPublic | System.Reflection.BindingFlags.Instance
)!;
string[] Errors(string path, string content)
{
    var kind = path.EndsWith(".razor") ? RazorFileKind.Component : RazorFileKind.Legacy;
    var doc = engine.Process(
        RazorSourceDocument.Create(content, path),
        kind,
        [],
        TagHelperCollection.Empty
    );
    var result = (RazorCSharpDocument)method.Invoke(doc, null)!;
    return result
        .Diagnostics
        .Where(x => x.Severity == RazorDiagnosticSeverity.Error)
        .Select(x => x.Id)
        .Order()
        .ToArray();
}
static IEnumerable<(int Kind, string Text, bool Missing)> Shape(SyntaxTree tree) => tree
    .GetRoot()
    .DescendantNodesAndTokens()
    .Select(n => (n.RawKind, n.IsToken ? n.AsToken().Text : "", n.IsMissing));
var options = CSharpParseOptions.Default.WithLanguageVersion(LanguageVersion.Preview);
foreach (var repo in args)
{
    int cs = 0, razor = 0, different = 0, errors = 0;
    foreach (var src in File.ReadLines(repo + ".files"))
    {
        var ext = Path.GetExtension(src);
        if (ext is not (".cs" or ".razor" or ".cshtml"))
            continue;
        var a = File.ReadAllText(src);
        var b = File.ReadAllText(repo + ".out" + src[repo.Length..]);
        if (a == b)
            continue;
        if (ext == ".cs")
        {
            cs++;
            var x = CSharpSyntaxTree.ParseText(a, options);
            var y = CSharpSyntaxTree.ParseText(b, options);
            if (!Shape(x).SequenceEqual(Shape(y)))
            {
                different++;
                Console.WriteLine("C# " + src);
            }
        }
        else
        {
            razor++;
            var x = Errors(src, a);
            var y = Errors(src, b);
            if (!x.SequenceEqual(y))
            {
                errors++;
                Console.WriteLine($"Razor {src}: {string.Join(',',x)} => {string.Join(',',y)}");
            }
        }
    }
    Console.WriteLine(
        $"{repo} {cs} C# changed, {different} different token or node sequences, {razor} Razor changed, {errors} different diagnostics"
    );
}
