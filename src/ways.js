// Windows and macOS: every way to convert an IR, in one window over the interface. The host calls
// $$askWay() and gets one message back: 'way:' and the name of the way, or nothing after it when
// the person closed the window.
window.$$askWay = function () {
    'use strict';
    var ways = [
        ['original', 'Like the original', 'The same result as the Windows program.'],
        ['closer', 'Closer', 'Much closer to the IR than the original. Echoes up to 10.4 ms.'],
        ['long', 'Up to 20 ms', 'The closest with the real IRs tried, most of all with room sound or far microphones. The slowest. Not measured on a unit yet.'],
        ['early', 'Closer 0.4', 'The Closer of the first versions: quicker, less close.'],
        ['silence', 'Keep the silence', 'Keeps the silence at the start of a RAW IR, to mix IRs from one session. A little less close.']
    ];
    var make = function (kind, style, text) {
        var e = document.createElement(kind);
        e.style.cssText = 'all:initial;box-sizing:border-box;font-family:Segoe UI,-apple-system,Helvetica,Arial,sans-serif;' + style;
        if (text) e.textContent = text;
        return e;
    };
    var cover = make('div', 'position:fixed;left:0;top:0;right:0;bottom:0;z-index:2147483647;background:rgba(0,0,0,.6);display:flex;align-items:center;justify-content:center;');
    var box = make('div', 'display:block;width:540px;max-width:94%;max-height:94%;overflow:auto;padding:20px;background:#22262c;border:1px solid #4a515c;border-radius:8px;');
    cover.id = '$$ways';
    box.setAttribute('role', 'dialog');
    box.setAttribute('aria-modal', 'true');
    box.setAttribute('aria-label', 'Convert IR');
    var before = document.activeElement;
    var answer = function (name) {
        window.removeEventListener('keydown', keys, true);
        cover.remove();
        if (before && before.focus) before.focus();
        window.ipc.postMessage('way:' + name);
    };
    box.append(
        make('div', 'display:block;color:#fff;font-size:18px;font-weight:600;', 'How should this IR be converted?'),
        make('div', 'display:block;color:#b9c0ca;font-size:13px;margin:6px 0 14px;', 'The GT-1000 keeps an imitation of the IR, not the IR itself. Turn the volume down before you listen.')
    );
    var button = function (name, title, words) {
        var b = make('button', 'display:block;width:100%;padding:10px 12px;margin:0 0 8px;background:#2f353d;border:1px solid #4a515c;border-radius:6px;cursor:pointer;text-align:left;');
        var light = function (on) { b.style.borderColor = on ? '#4db2ff' : '#4a515c'; b.style.background = on ? '#39424d' : '#2f353d'; };
        b.type = 'button';
        b.dataset.way = name;
        b.append(make('div', 'display:block;cursor:pointer;color:#fff;font-size:15px;font-weight:600;', title));
        if (words) b.append(make('div', 'display:block;cursor:pointer;color:#b9c0ca;font-size:13px;margin-top:2px;', words));
        b.onfocus = function () { light(true); };
        b.onblur = function () { light(false); };
        b.onmouseenter = function () { b.focus(); };
        b.onclick = function () { answer(name); };
        box.append(b);
        return b;
    };
    var buttons = ways.map(function (w) { return button(w[0], w[1], w[2]); });
    buttons.push(button('', 'Cancel'));
    // The interface must not get the keys meant for this window.
    var keys = function (e) {
        var at = buttons.indexOf(document.activeElement);
        var step = e.key === 'ArrowDown' || (e.key === 'Tab' && !e.shiftKey) ? 1 : e.key === 'ArrowUp' || e.key === 'Tab' ? -1 : 0;
        e.stopImmediatePropagation();
        e.preventDefault();
        if (e.key === 'Escape') answer('');
        else if (step) buttons[(at + step + buttons.length) % buttons.length].focus();
        else if ((e.key === 'Enter' || e.key === ' ') && at >= 0 && !e.repeat) buttons[at].click();
    };
    window.addEventListener('keydown', keys, true);
    ['mousedown', 'mouseup', 'click', 'wheel'].forEach(function (k) { cover.addEventListener(k, function (e) { e.stopPropagation(); }); });
    cover.append(box);
    document.body.append(cover);
    buttons[1].focus();
};
