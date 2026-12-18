# What happened to the 23 files?

RazorForge 0.1.5 accepts 21 of the 23 files rejected by 0.1.4. Seven changed, ten passed formatting unchanged and four are preserved as data. The two remaining errors come from tests that rely on invalid input. Both files stay untouched and cause exit code 2.

## Recheck without deliberately broken fixtures

The [main results](README.md) include both errors. To check a formatted test copy without those fixtures, use the [Orchard Core](fixtures/OrchardCore.razorforgeignore) or [ASP.NET Core](fixtures/aspnetcore.razorforgeignore) rule. Each matches one exact path. In the [reproduction directory](README.md#reproduce) run this after the unfiltered test.

```bash
for repo in OrchardCore aspnetcore; do
  cp -n "$RF/benchmarks/fixtures/$repo.razorforgeignore" "$repo.out/.razorforgeignore"
  (cd "$repo.out" && razorforge check . --verbose)
done
```

## Results by input

| Input at tested revision | Result in 0.1.5 |
| --- | --- |
| [test/OrchardCore.Tests.Modules/Errors.OrchardCoreModules.TwoPlus/Root.cs](https://github.com/OrchardCMS/OrchardCore/blob/07eaff605c59cc4bbb956ee357c045935ebf3a74/test/OrchardCore.Tests.Modules/Errors.OrchardCoreModules.TwoPlus/Root.cs) | **Rejected** · Deliberate extra closing brace |
| [eng/sdl-tsa-vars.config](https://github.com/dotnet/aspnetcore/blob/e57b0c26a1815ead6927d904ebd37e92961a6a5d/eng/sdl-tsa-vars.config) | Preserved · Command arguments |
| [src/Hosting/Server.IntegrationTesting/src/Http.config](https://github.com/dotnet/aspnetcore/blob/e57b0c26a1815ead6927d904ebd37e92961a6a5d/src/Hosting/Server.IntegrationTesting/src/Http.config) | Preserved · Empty configuration |
| [src/Http/Routing/src/Matching/ILEmitTrieFactory.cs](https://github.com/dotnet/aspnetcore/blob/e57b0c26a1815ead6927d904ebd37e92961a6a5d/src/Http/Routing/src/Matching/ILEmitTrieFactory.cs) | Formatted · Preserved the disabled branch with the incomplete call |
| [src/Mvc/test/Mvc.FunctionalTests/compiler/resources/HtmlGenerationWebSite.HtmlGeneration_Home.Link.Encoded.html](https://github.com/dotnet/aspnetcore/blob/e57b0c26a1815ead6927d904ebd37e92961a6a5d/src/Mvc/test/Mvc.FunctionalTests/compiler/resources/HtmlGenerationWebSite.HtmlGeneration_Home.Link.Encoded.html) | Preserved · Encoded JavaScript snapshot |
| [src/Mvc/test/Mvc.FunctionalTests/compiler/resources/HtmlGenerationWebSite.HtmlGeneration_Home.Script.Encoded.html](https://github.com/dotnet/aspnetcore/blob/e57b0c26a1815ead6927d904ebd37e92961a6a5d/src/Mvc/test/Mvc.FunctionalTests/compiler/resources/HtmlGenerationWebSite.HtmlGeneration_Home.Script.Encoded.html) | Preserved · Encoded markup snapshot |
| [src/Mvc/test/WebSites/ErrorPageMiddlewareWebSite/Views/ErrorPageMiddleware/ParserError.cshtml](https://github.com/dotnet/aspnetcore/blob/e57b0c26a1815ead6927d904ebd37e92961a6a5d/src/Mvc/test/WebSites/ErrorPageMiddlewareWebSite/Views/ErrorPageMiddleware/ParserError.cshtml) | **Rejected** · [ErrorPageTests](https://github.com/dotnet/aspnetcore/blob/e57b0c26a1815ead6927d904ebd37e92961a6a5d/src/Mvc/test/Mvc.FunctionalTests/ErrorPageTests.cs#L94) expects a Razor parser error |
| [src/ProjectTemplates/Web.ProjectTemplates/content/BlazorWeb-CSharp/BlazorWebCSharp.1/Components/Routes.razor](https://github.com/dotnet/aspnetcore/blob/e57b0c26a1815ead6927d904ebd37e92961a6a5d/src/ProjectTemplates/Web.ProjectTemplates/content/BlazorWeb-CSharp/BlazorWebCSharp.1/Components/Routes.razor) | Passed · Conditional template |
| [src/ProjectTemplates/Web.ProjectTemplates/content/BlazorWeb-CSharp/BlazorWebCSharp.1/Properties/launchSettings.json](https://github.com/dotnet/aspnetcore/blob/e57b0c26a1815ead6927d904ebd37e92961a6a5d/src/ProjectTemplates/Web.ProjectTemplates/content/BlazorWeb-CSharp/BlazorWebCSharp.1/Properties/launchSettings.json) | Passed · Conditional template |
| [src/ProjectTemplates/Web.ProjectTemplates/content/ComponentsWebAssembly-CSharp/Properties/launchSettings.json](https://github.com/dotnet/aspnetcore/blob/e57b0c26a1815ead6927d904ebd37e92961a6a5d/src/ProjectTemplates/Web.ProjectTemplates/content/ComponentsWebAssembly-CSharp/Properties/launchSettings.json) | Passed · Conditional template |
| [src/ProjectTemplates/Web.ProjectTemplates/content/ComponentsWebAssembly-CSharp/wwwroot/appsettings.json](https://github.com/dotnet/aspnetcore/blob/e57b0c26a1815ead6927d904ebd37e92961a6a5d/src/ProjectTemplates/Web.ProjectTemplates/content/ComponentsWebAssembly-CSharp/wwwroot/appsettings.json) | Passed · Conditional template |
| [src/ProjectTemplates/Web.ProjectTemplates/content/EmptyWeb-CSharp/Properties/launchSettings.json](https://github.com/dotnet/aspnetcore/blob/e57b0c26a1815ead6927d904ebd37e92961a6a5d/src/ProjectTemplates/Web.ProjectTemplates/content/EmptyWeb-CSharp/Properties/launchSettings.json) | Passed · Conditional template |
| [src/ProjectTemplates/Web.ProjectTemplates/content/EmptyWeb-FSharp/Properties/launchSettings.json](https://github.com/dotnet/aspnetcore/blob/e57b0c26a1815ead6927d904ebd37e92961a6a5d/src/ProjectTemplates/Web.ProjectTemplates/content/EmptyWeb-FSharp/Properties/launchSettings.json) | Passed · Conditional template |
| [src/ProjectTemplates/Web.ProjectTemplates/content/RazorPagesWeb-CSharp/Pages/Index.cshtml](https://github.com/dotnet/aspnetcore/blob/e57b0c26a1815ead6927d904ebd37e92961a6a5d/src/ProjectTemplates/Web.ProjectTemplates/content/RazorPagesWeb-CSharp/Pages/Index.cshtml) | Passed · Conditional template |
| [src/ProjectTemplates/Web.ProjectTemplates/content/RazorPagesWeb-CSharp/Properties/launchSettings.json](https://github.com/dotnet/aspnetcore/blob/e57b0c26a1815ead6927d904ebd37e92961a6a5d/src/ProjectTemplates/Web.ProjectTemplates/content/RazorPagesWeb-CSharp/Properties/launchSettings.json) | Passed · Conditional template |
| [src/ProjectTemplates/Web.ProjectTemplates/content/RazorPagesWeb-CSharp/appsettings.json](https://github.com/dotnet/aspnetcore/blob/e57b0c26a1815ead6927d904ebd37e92961a6a5d/src/ProjectTemplates/Web.ProjectTemplates/content/RazorPagesWeb-CSharp/appsettings.json) | Passed · Conditional template |
| [src/ProjectTemplates/Web.ProjectTemplates/content/StarterWeb-CSharp/Properties/launchSettings.json](https://github.com/dotnet/aspnetcore/blob/e57b0c26a1815ead6927d904ebd37e92961a6a5d/src/ProjectTemplates/Web.ProjectTemplates/content/StarterWeb-CSharp/Properties/launchSettings.json) | Passed · Conditional template |
| [src/ProjectTemplates/Web.ProjectTemplates/content/StarterWeb-CSharp/Views/Home/Index.cshtml](https://github.com/dotnet/aspnetcore/blob/e57b0c26a1815ead6927d904ebd37e92961a6a5d/src/ProjectTemplates/Web.ProjectTemplates/content/StarterWeb-CSharp/Views/Home/Index.cshtml) | Passed · Conditional template |
| [src/ProjectTemplates/Web.ProjectTemplates/content/StarterWeb-CSharp/appsettings.json](https://github.com/dotnet/aspnetcore/blob/e57b0c26a1815ead6927d904ebd37e92961a6a5d/src/ProjectTemplates/Web.ProjectTemplates/content/StarterWeb-CSharp/appsettings.json) | Passed · Conditional template |
| [src/ProjectTemplates/Web.ProjectTemplates/content/StarterWeb-FSharp/Properties/launchSettings.json](https://github.com/dotnet/aspnetcore/blob/e57b0c26a1815ead6927d904ebd37e92961a6a5d/src/ProjectTemplates/Web.ProjectTemplates/content/StarterWeb-FSharp/Properties/launchSettings.json) | Passed · Conditional template |
| [src/ProjectTemplates/Web.ProjectTemplates/content/WebApi-CSharp/Properties/launchSettings.json](https://github.com/dotnet/aspnetcore/blob/e57b0c26a1815ead6927d904ebd37e92961a6a5d/src/ProjectTemplates/Web.ProjectTemplates/content/WebApi-CSharp/Properties/launchSettings.json) | Passed · Conditional template |
| [src/ProjectTemplates/Web.ProjectTemplates/content/WebApi-CSharp/appsettings.json](https://github.com/dotnet/aspnetcore/blob/e57b0c26a1815ead6927d904ebd37e92961a6a5d/src/ProjectTemplates/Web.ProjectTemplates/content/WebApi-CSharp/appsettings.json) | Passed · Conditional template |
| [src/ProjectTemplates/Web.ProjectTemplates/content/WebApi-FSharp/Properties/launchSettings.json](https://github.com/dotnet/aspnetcore/blob/e57b0c26a1815ead6927d904ebd37e92961a6a5d/src/ProjectTemplates/Web.ProjectTemplates/content/WebApi-FSharp/Properties/launchSettings.json) | Passed · Conditional template |
