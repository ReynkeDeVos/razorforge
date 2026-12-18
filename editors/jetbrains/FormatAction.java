package dev.reynkedevos.razorforge;

import com.intellij.application.options.CodeStyle;
import com.intellij.formatting.FormattingContext;
import com.intellij.formatting.service.FormattingService;
import com.intellij.openapi.actionSystem.*;
import com.intellij.openapi.project.DumbAwareAction;
import com.intellij.openapi.util.TextRange;
import java.util.List;

public final class FormatAction extends DumbAwareAction {
    public ActionUpdateThread getActionUpdateThread() { return ActionUpdateThread.BGT; }

    public void update(AnActionEvent event) {
        var file = event.getData(CommonDataKeys.PSI_FILE);
        var editor = event.getData(CommonDataKeys.EDITOR);
        event.getPresentation().setEnabledAndVisible(file != null && editor != null && !editor.isViewer()
            && file.isWritable() && FormattingService.EP_NAME.findExtensionOrFail(RazorForge.class).canFormat(file));
    }

    public void actionPerformed(AnActionEvent event) {
        var file = event.getData(CommonDataKeys.PSI_FILE);
        var editor = event.getData(CommonDataKeys.EDITOR);
        if (file == null || editor == null || editor.isViewer() || !file.isWritable()) return;
        var doc = editor.getDocument();
        var context = FormattingContext.create(file, CodeStyle.getSettings(file));
        FormattingService.EP_NAME.findExtensionOrFail(RazorForge.class).formatDocument(
            doc, List.of(TextRange.from(0, doc.getTextLength())), context, false, false);
    }
}
