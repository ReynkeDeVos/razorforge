package dev.reynkedevos.razorforge;

import com.intellij.execution.ExecutionException;
import com.intellij.execution.configurations.GeneralCommandLine;
import com.intellij.execution.process.CapturingProcessHandler;
import com.intellij.formatting.service.AsyncDocumentFormattingService;
import com.intellij.formatting.service.AsyncFormattingRequest;
import com.intellij.ide.plugins.PluginManagerCore;
import com.intellij.openapi.extensions.PluginId;
import com.intellij.psi.PsiFile;
import java.io.IOException;
import java.util.Locale;
import java.util.Set;
import static java.nio.charset.StandardCharsets.UTF_8;

public final class RazorForge extends AsyncDocumentFormattingService {
    private static final Set<String> EXTENSIONS = Set.of(
        "cs", "csx", "razor", "cshtml", "xml", "csproj", "props", "targets",
        "slnx", "proj", "resx", "nuspec", "runsettings", "pubxml", "config",
        "ruleset", "dcproj", "html", "htm", "js", "mjs", "cjs", "ts", "mts", "cts",
        "slnf", "webmanifest", "json", "jsonc", "yaml", "yml", "css", "scss"
    );

    public String getName() { return "RazorForge"; }
    protected String getNotificationGroupId() { return getName(); }
    public Set<Feature> getFeatures() { return Set.of(); }

    public boolean canFormat(PsiFile file) {
        var path = file.getVirtualFile();
        return path != null && path.isInLocalFileSystem() && path.getExtension() != null
            && EXTENSIONS.contains(path.getExtension().toLowerCase(Locale.ROOT));
    }

    protected FormattingTask createFormattingTask(AsyncFormattingRequest request) {
        var file = request.getIOFile();
        if (file == null || request.canChangeWhitespaceOnly()) return null;
        var plugin = PluginManagerCore.getPlugin(PluginId.getId("dev.reynkedevos.razorforge"));
        var exe = plugin.getPluginPath().resolve("bin/razorforge").toFile();
        return new FormattingTask() {
            private volatile CapturingProcessHandler process;
            private volatile boolean cancelled;

            public void run() {
                try {
                    if (!exe.canExecute() && !exe.setExecutable(true, true))
                        throw new IOException("Cannot execute " + exe);
                    var command = new GeneralCommandLine(exe.getPath(), "--stdin-filepath", file.getAbsolutePath())
                        .withCharset(UTF_8);
                    process = new CapturingProcessHandler(command);
                    if (cancelled) return;
                    String input = request.getDocumentText();
                    try (var stdin = process.getProcessInput()) {
                        stdin.write(input.getBytes(UTF_8));
                    }
                    var result = process.runProcess(15000);
                    if (cancelled) return;
                    if (result.isTimeout()) throw new IOException("Formatting timed out");
                    if (result.getExitCode() != 0) throw new IOException(result.getStderr());
                    String text = result.getStdout().replace("\r\n", "\n");
                    if (!input.isBlank() && text.isBlank()) throw new IOException("Empty output");
                    request.onTextReady(text.startsWith("\uFEFF") ? text.substring(1) : text);
                } catch (IOException | ExecutionException e) {
                    if (!cancelled) request.onError(getName(), e.toString());
                } finally {
                    if (process != null && !process.isProcessTerminated()) process.destroyProcess();
                }
            }

            public boolean cancel() {
                cancelled = true;
                if (process != null) process.destroyProcess();
                return true;
            }
        };
    }
}
