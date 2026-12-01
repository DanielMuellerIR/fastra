#include "FastraMarkdownMark.h"

#include <arpa/inet.h>
#include <stdint.h>
#include <string.h>
#include <strings.h>
#include <houdini.h>
#include <render.h>

static int is_hex_digit(unsigned char c) {
    return (c >= '0' && c <= '9') || (c >= 'a' && c <= 'f') || (c >= 'A' && c <= 'F');
}

/// Prüft eine RFC-6874-ZoneID: `1*( unreserved / pct-encoded )`.
static int is_valid_ipv6_zone(const char *start, const char *end) {
    if (start >= end) return 0;
    for (const char *p = start; p < end; ++p) {
        unsigned char c = (unsigned char)*p;
        if ((c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z') || (c >= '0' && c <= '9') ||
            c == '-' || c == '.' || c == '_' || c == '~') {
            continue;
        }
        if (c == '%' && p + 2 < end && is_hex_digit((unsigned char)p[1]) && is_hex_digit((unsigned char)p[2])) {
            p += 2;
            continue;
        }
        return 0;
    }
    return 1;
}

static const char *ipv6_host(const char *url, const char **end) {
    const char *authority;
    if (strncasecmp(url, "http://", 7) == 0) {
        authority = url + 7;
    } else if (strncasecmp(url, "https://", 8) == 0) {
        authority = url + 8;
    } else {
        return NULL;
    }

    size_t length = strcspn(authority, "/?#");
    const char *start = authority;
    const char *limit = authority + length;
    for (const char *p = authority; p < limit; ++p) {
        if (*p == '@') start = p + 1;
    }
    if (start == limit || *start != '[') return NULL;
    const char *close = memchr(start, ']', limit - start);
    if (close == NULL || (close + 1 < limit && close[1] != ':')) return NULL;

    const char *addr_start = start + 1;
    const char *addr_end = close;
    const char *pct = memchr(addr_start, '%', close - addr_start);
    if (pct != NULL) {
        if (close - pct < 4 || pct[1] != '2' || pct[2] != '5') return NULL;
        if (!is_valid_ipv6_zone(pct + 3, close)) return NULL;
        addr_end = pct;
    }

    char address[INET6_ADDRSTRLEN];
    size_t size = addr_end - addr_start;
    if (size >= sizeof(address)) return NULL;
    memcpy(address, addr_start, size);
    address[size] = '\0';
    struct in6_addr parsed;
    if (inet_pton(AF_INET6, address, &parsed) != 1) return NULL;
    *end = close + 1;
    return start;
}

/// cmarks Escape-Regeln gelten für die ganze URL außer dem IPv6-Hostliteral.
static void render_ipv6_link(cmark_syntax_extension *extension,
                             cmark_html_renderer *renderer, cmark_node *node,
                             cmark_event_type event, int options) {
    (void)extension;
    (void)options;
    cmark_strbuf *html = renderer->html;
    if (event == CMARK_EVENT_EXIT) {
        cmark_strbuf_puts(html, "</a>");
        return;
    }
    const char *url = cmark_node_get_url(node);
    const char *end;
    const char *host = url == NULL ? NULL : ipv6_host(url, &end);
    cmark_strbuf_puts(html, "<a href=\"");
    if (host != NULL) {
        houdini_escape_href(html, (const uint8_t *)url, host - url);
        cmark_strbuf_put(html, (const uint8_t *)host, end - host);
        houdini_escape_href(html, (const uint8_t *)end, strlen(end));
    } else if (url != NULL) {
        houdini_escape_href(html, (const uint8_t *)url, strlen(url));
    }
    const char *title = cmark_node_get_title(node);
    if (title != NULL && *title) {
        cmark_strbuf_puts(html, "\" title=\"");
        houdini_escape_html0(html, (const uint8_t *)title, strlen(title), 0);
    }
    cmark_strbuf_puts(html, "\">");
}

int fastra_preserve_ipv6_link(cmark_node *node, cmark_syntax_extension *extension) {
    if (node == NULL || cmark_node_get_type(node) != CMARK_NODE_LINK) return 1;
    const char *url = cmark_node_get_url(node);
    const char *end;
    if (url == NULL || ipv6_host(url, &end) == NULL) return 1;
    if (extension == NULL) return 0;
    return cmark_node_set_syntax_extension(node, extension);
}

/// Liest einen vollständigen Lauf von Gleichheitszeichen. Nur exakt zwei
/// Zeichen werden zum Delimiter; längere Läufe bleiben normaler Text.
static cmark_node *match_mark(cmark_syntax_extension *extension,
                              cmark_parser *parser,
                              cmark_node *parent,
                              unsigned char character,
                              cmark_inline_parser *inline_parser) {
    (void)extension;
    (void)parser;
    (void)parent;

    if (character != '=') {
        return NULL;
    }

    int left_flanking = 0;
    int right_flanking = 0;
    int punctuation_before = 0;
    int punctuation_after = 0;
    char buffer[101];
    int delimiters = cmark_inline_parser_scan_delimiters(
        inline_parser,
        sizeof(buffer) - 1,
        '=',
        &left_flanking,
        &right_flanking,
        &punctuation_before,
        &punctuation_after
    );
    (void)punctuation_before;
    (void)punctuation_after;

    memset(buffer, '=', delimiters);
    buffer[delimiters] = '\0';

    cmark_node *text = cmark_node_new(CMARK_NODE_TEXT);
    if (text == NULL || !cmark_node_set_literal(text, buffer)) {
        cmark_node_free(text);
        return NULL;
    }

    if (delimiters == 2 && (left_flanking || right_flanking)) {
        cmark_inline_parser_push_delimiter(
            inline_parser,
            character,
            left_flanking,
            right_flanking,
            text
        );
    }
    return text;
}

/// Kontrollierte Inline-Tags erhalten die schon geparsten Geschwister.
/// GFM-Tabellenzellen erlauben keine CUSTOM_INLINE-Knoten; der frühere
/// Knotentausch scheiterte dort und entfernte trotzdem beide Delimiter.
/// Die festen Tags durchlaufen dieselbe HTML-Positivliste wie Inline-HTML.
static delimiter *insert_mark(cmark_syntax_extension *extension,
                              cmark_parser *parser,
                              cmark_inline_parser *inline_parser,
                              delimiter *opener,
                              delimiter *closer) {
    (void)extension;
    (void)parser;

    delimiter *result = closer->next;
    cmark_node *mark = opener->inl_text;

    if (!cmark_node_set_type(mark, CMARK_NODE_HTML_INLINE)
        || !cmark_node_set_literal(mark, "<mark>")
        || !cmark_node_set_type(closer->inl_text, CMARK_NODE_HTML_INLINE)
        || !cmark_node_set_literal(closer->inl_text, "</mark>")) {
        goto remove_delimiters;
    }

remove_delimiters:
    {
        delimiter *item = closer;
        while (item != NULL && item != opener) {
            delimiter *previous = item->previous;
            cmark_inline_parser_remove_delimiter(inline_parser, item);
            item = previous;
        }
        cmark_inline_parser_remove_delimiter(inline_parser, opener);
    }
    return result;
}

cmark_syntax_extension *fastra_mark_extension_new(void) {
    cmark_syntax_extension *extension = cmark_syntax_extension_new("fastra-mark");
    if (extension == NULL) {
        return NULL;
    }

    cmark_mem *memory = cmark_get_default_mem_allocator();
    cmark_llist *special_characters = cmark_llist_append(
        memory,
        NULL,
        (void *)(uintptr_t)'='
    );
    if (special_characters == NULL) {
        cmark_syntax_extension_free(memory, extension);
        return NULL;
    }

    cmark_syntax_extension_set_match_inline_func(extension, match_mark);
    cmark_syntax_extension_set_html_render_func(extension, render_ipv6_link);
    cmark_syntax_extension_set_inline_from_delim_func(extension, insert_mark);
    cmark_syntax_extension_set_special_inline_chars(extension, special_characters);
    cmark_syntax_extension_set_emphasis(extension, 1);
    return extension;
}

void fastra_mark_extension_free(cmark_syntax_extension *extension) {
    if (extension != NULL) {
        cmark_syntax_extension_free(cmark_get_default_mem_allocator(), extension);
    }
}
