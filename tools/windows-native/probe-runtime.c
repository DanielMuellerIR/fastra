#include <pango/pangocairo.h>
#include <gtksourceview/gtksource.h>
#include <stdio.h>
#include <windows.h>

int main(void)
{
    SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX);
    HMODULE gtk = LoadLibraryW(L"libgtk-4-1.dll");
    HMODULE pango = GetModuleHandleW(L"libpango-1.0-0.dll");
    if (!gtk || !pango) {
        fprintf(stderr, "GTK/Pango DLL load failed (Win32 %lu)\n", GetLastError());
        return 1;
    }

    typedef unsigned int (*ValueFunction)(void);
    ValueFunction gtk_major = (ValueFunction)GetProcAddress(gtk, "gtk_get_major_version");
    ValueFunction gtk_minor = (ValueFunction)GetProcAddress(gtk, "gtk_get_minor_version");
    ValueFunction gtk_micro = (ValueFunction)GetProcAddress(gtk, "gtk_get_micro_version");
    ValueFunction capability = (ValueFunction)GetProcAddress(pango, "pango_fastra_wrap_capability_v1");
    if (!gtk_major || !gtk_minor || !gtk_micro ||
        gtk_major() != 4 || gtk_minor() != 24 || gtk_micro() != 2 ||
        pango_version() != PANGO_VERSION_ENCODE(1, 59, 0) ||
        !capability || capability() != 0x46570002u) {
        fprintf(stderr, "Unexpected GTK/Pango version or missing Pango wrap capability\n");
        return 2;
    }

    // Der zweite Tab passt nicht mehr auf die erste Zeile. Auf der
    // Folgezeile muss der Tab weiter am Anfang des Textfragments stehen.
    PangoContext *context = pango_font_map_create_context(pango_cairo_font_map_get_default());
    PangoLayout *layout = pango_layout_new(context);
    PangoTabArray *tabs = pango_tab_array_new_with_positions(
        2, TRUE, PANGO_TAB_LEFT, 20, PANGO_TAB_LEFT, 80);
    pango_layout_set_width(layout, 40 * PANGO_SCALE);
    pango_layout_set_wrap(layout, PANGO_WRAP_CHAR);
    pango_layout_set_tabs(layout, tabs);
    pango_layout_set_text(layout, "a\t\tb", -1);
    PangoLayoutLine *first = pango_layout_get_line_readonly(layout, 0);
    PangoLayoutLine *second = pango_layout_get_line_readonly(layout, 1);
    int wrapped = first && first->length == 2 && second && second->length >= 1;
    pango_tab_array_free(tabs);
    g_object_unref(layout);
    g_object_unref(context);
    if (!wrapped) {
        fprintf(stderr, "Pango tab-wrap regression\n");
        return 3;
    }
    /* Klassen laden, ohne dafür ein Fenster oder eine Sitzung zu benötigen. */
    GObjectClass *buffer = g_type_class_ref(GTK_SOURCE_TYPE_BUFFER);
    GObjectClass *view = g_type_class_ref(GTK_SOURCE_TYPE_VIEW);
    if (!g_signal_lookup("preflight-commit", GTK_TYPE_TEXT_VIEW) ||
        !g_signal_lookup("fastra-preflight-edits-v1", GTK_TYPE_TEXT_BUFFER) ||
        !g_object_class_find_property(buffer, "fastra-preflight-line-bytes-v1") ||
        !g_object_class_find_property(buffer, "fastra-iter-metadata-abi-v1") ||
        !g_object_class_find_property(buffer, "fastra-edit-plan-abi-v1") ||
        !g_object_class_find_property(view, "fastra-return-plan-abi-v1")) {
        fprintf(stderr, "GTK/GtkSourceView input preflight missing\n");
        return 4;
    }
    /* Der History-Patch hat kein eigenes Signal. Sein Verhalten auch bei
       einer wiederverwendeten GTK-DLL vor der Freigabe prüfen. */
    GtkTextBuffer *history = gtk_text_buffer_new(NULL);
    gtk_text_buffer_set_enable_undo(history, TRUE);
    gtk_text_buffer_insert_at_cursor(history, "λ", -1);
    gtk_text_buffer_undo(history);
    gtk_text_buffer_begin_user_action(history);
    gtk_text_buffer_end_user_action(history);
    gboolean redo = gtk_text_buffer_get_char_count(history) == 0 &&
                    gtk_text_buffer_get_can_redo(history);
    if (redo)
        gtk_text_buffer_redo(history);
    redo = redo && gtk_text_buffer_get_char_count(history) == 1;
    g_object_unref(history);
    if (!redo) {
        fprintf(stderr, "GTK empty user action lost redo\n");
        return 5;
    }
    puts("GTK 4.24.2, history redo, GtkSourceView input preflight, Pango 1.59.0, wrap capability 0x46570002");
    return 0;
}
