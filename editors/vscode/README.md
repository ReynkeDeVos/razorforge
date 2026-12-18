# RazorForge

Install the VSIX for the operating system and architecture running your VS Code workspace. The formatter is included. Open a file on disk and choose **Format Document With… → RazorForge**. To use it by default, select **Configure Default Formatter… → RazorForge** for each desired language.

For automatic formatting, enable **Editor: Format On Save** in the language's settings. For example, use the following for C# and Razor with or without Microsoft’s C# extension.

```json
{
  "[csharp][razor][aspnetcorerazor]": {
    "editor.defaultFormatter": "razorforge.razorforge",
    "editor.formatOnSave": true
  }
}
```

The formatter reads your current buffer, including unsaved edits. Save untitled buffers to a supported filename first. The extension supports C#, Razor, .NET project files, XML, HTML, CSS, SCSS, JavaScript, TypeScript, solution filters, web manifests, JSON, JSONC and YAML.
