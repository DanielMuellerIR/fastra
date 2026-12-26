(() => {
    'use strict';
    if (window !== window.top || location.origin !== __ORIGIN__ ||
        !/^\/document\/[0-9a-f]{64}\.html$/.test(location.pathname)) return;

    const token = __TOKEN__;
    const limits = __LIMITS__;
    const stringify = JSON.stringify;
    const webview = window.chrome.webview;
    const post = webview.postMessage.bind(webview);
    const encoder = new TextEncoder();
    const encode = encoder.encode.bind(encoder);
    const isArray = Array.isArray;
    const isInteger = Number.isSafeInteger;
    const record = (properties) => assign(create(null), properties);
    const assign = Object.assign;
    const create = Object.create;
    const send = (envelope) => {
        const message = stringify(record(envelope));
        if (message.length <= __MAX_MESSAGE__ && encode(message).length <= __MAX_MESSAGE__) post(message);
    };
    const handlers = Object.create(null);
    for (const [channel, limit] of Object.entries(limits)) {
        handlers[channel] = Object.freeze({
            postMessage(payload) {
                if (payload === null || typeof payload !== 'object' || isArray(payload)) return;
                const body = stringify(payload);
                if (typeof body !== 'string' || body.length > limit || encode(body).length > limit) return;
                send({ channel, token, payload });
            }
        });
    }
    // Nur ein nativer Aufruf kennt das Token für eine ausstehende Antwort.
    Object.defineProperty(window, '__fastraReply', {
        value: Object.freeze((secret, reply, ok, text, truthy, boolean) => {
            if (secret !== token || !isInteger(reply) || reply < 1) return;
            send({ token, reply, payload: record({ ok, text, truthy, boolean }) });
        }),
        writable: false,
        configurable: false
    });
    Object.defineProperty(window, 'webkit', {
        value: Object.freeze({ messageHandlers: Object.freeze(handlers) }),
        writable: false,
        configurable: false
    });
})();
