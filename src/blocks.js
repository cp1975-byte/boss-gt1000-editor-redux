// The block library, added to the editor's own page by Boss GT-1000 Editor Redux: a LIBRARY button beside each
// block's STOMPBOX button saves that block's settings as a file of its own, and loads saved ones
// back into the patch being edited, the way the editor itself does when the unit sends them.
// After the person's own blocks come the ready-made ones of ready_blocks.js.
(function () {
    'use strict';
    if (window.$$blocks) return;
    window.$$blocks = true;

    // The FX sounds each FX block keeps side by side, after its common part.
    var FX_SOUNDS = ['AGSim', 'AcReso', 'AWah', 'Chorus', 'CVibe', 'Comp', 'Defretter', 'Feedbacker',
        'Flanger', 'Harmonist', 'Humanizer', 'Octave', 'Overtone', 'Pan', 'Phaser', 'PitchShift', 'RingMod',
        'Rotary', 'SitarSim', 'Slicer', 'SlowGear', 'SoundHold', 'SBend', 'Tremolo', 'TWah', 'Vibrato'];
    var FX_MORE = ['ChorusBass', 'FlangerBass'];
    var FX_LAST = ['Dist', 'MasterFx'];
    // The numbers in FX TYPE that play each sound. The bass version of some shares its part.
    var FX_TYPES = {
        AGSim: [0], AcReso: [1], AWah: [2], Chorus: [3], CVibe: [4], Comp: [5], Defretter: [6, 27], Feedbacker: [7],
        Flanger: [8], Harmonist: [9], Humanizer: [10], Octave: [11, 29], Overtone: [12], Pan: [13], Phaser: [14],
        PitchShift: [15], RingMod: [16], Rotary: [17], SitarSim: [18], Slicer: [19], SlowGear: [20, 30], SoundHold: [21],
        SBend: [22], TWah: [23, 31], Tremolo: [24], Vibrato: [25], ChorusBass: [26], FlangerBass: [28], Dist: [32]
    };

    function fxParts(n) {
        var p = { main: n < 4 ? 'Temp_patch%fx(' + n + ')%fx' : 'Temp_patch3%fx(4)%fx' };
        FX_SOUNDS.forEach(function (s) {
            p[s] = n < 4 ? 'Temp_patch%fx(' + n + ')%fx' + s : 'Temp_patch3%fx4' + s;
        });
        FX_MORE.forEach(function (s) { p[s] = (n < 4 ? 'Temp_patch2%fx' : 'Temp_patch3%fx') + n + s; });
        FX_LAST.forEach(function (s) { p[s] = 'Temp_patch3%fx' + n + s; });
        return p;
    }

    function one(kind, label, bid) { return { kind: kind, label: label, parts: { main: bid } }; }

    // Each block of the patch: its kind, and where the editor keeps each of its parts.
    var BLOCKS = {
        cmp: one('comp', 'Compressor', 'Temp_patch%comp'),
        ds1: one('dist', 'Distortion', 'Temp_patch%dist(1)'),
        ds2: one('dist', 'Distortion', 'Temp_patch%dist(2)'),
        amp1: one('preamp', 'Preamp', 'Temp_patch%preamp(1)'),
        amp2: one('preamp', 'Preamp', 'Temp_patch%preamp(2)'),
        ns1: one('ns', 'Noise suppressor', 'Temp_patch%ns(1)'),
        ns2: one('ns', 'Noise suppressor', 'Temp_patch%ns(2)'),
        eq1: one('eq', 'Equalizer', 'Temp_patch%eq(1)'),
        eq2: one('eq', 'Equalizer', 'Temp_patch%eq(2)'),
        eq3: one('eq', 'Equalizer', 'Temp_patch%eq(3)'),
        eq4: one('eq', 'Equalizer', 'Temp_patch%eq(4)'),
        dly1: one('delay', 'Delay', 'Temp_patch%delay(1)'),
        dly2: one('delay', 'Delay', 'Temp_patch%delay(2)'),
        dly3: one('delay', 'Delay', 'Temp_patch%delay(3)'),
        dly4: one('delay', 'Delay', 'Temp_patch%delay(4)'),
        mdly: { kind: 'mdly', label: 'Master delay', parts: { main: 'Temp_patch%mstDelay', more: 'Temp_patch2%mstDelay' } },
        cho: one('chorus', 'Chorus', 'Temp_patch%chorus'),
        fx1: { kind: 'fx', label: 'FX', parts: fxParts(1) },
        fx2: { kind: 'fx', label: 'FX', parts: fxParts(2) },
        fx3: { kind: 'fx', label: 'FX', parts: fxParts(3) },
        fx4: { kind: 'fx', label: 'FX', parts: fxParts(4) },
        rev: one('reverb', 'Reverb', 'Temp_patch%reverb'),
        pdl: one('pedal', 'Pedal FX', 'Temp_patch%pedalFx')
    };

    // A call to Boss GT-1000 Editor Redux, answered at once: a value, or an error.
    function host(name, args) {
        var request = ['$$blk_' + name].concat((args || []).map(function (a) { return encodeURIComponent(String(a)); }));
        var reply = String(window.prompt(request.join('\f')) || '');
        if (reply.charAt(0) === '!') throw new Error(reply.slice(1));
        return reply.charAt(0) === 's' ? reply.slice(1) : '';
    }

    function data(bid) {
        var d = window.Parameter && Parameter.paramSet[bid];
        return Array.isArray(d) ? d : null;
    }

    function connected() {
        try {
            return midiConnectionController.getCurrentMIDI() !== null;
        } catch (e) {
            return false;
        }
    }

    // The STOMPBOX the block uses in this patch, 0 for none. An FX has one for each of its
    // types: the one given, or the one it's set to.
    function stompbox(key, type) {
        try {
            var fx = null;
            if (type !== undefined) {
                fx = type;
            } else if (stompboxController.isFxKey(key)) {
                var item = _items[key + '-type'];
                fx = Parameter.value(item.pid, INTEGER1x7, 0);
            }
            return stompboxController.getCurrentStomboxNum(key, fx) || 0;
        } catch (e) {
            return 0;
        }
    }

    function today() {
        var d = new Date();
        function two(n) { return (n < 10 ? '0' : '') + n; }
        return d.getFullYear() + '-' + two(d.getMonth() + 1) + '-' + two(d.getDate()) + ' ' + two(d.getHours()) + ':' + two(d.getMinutes());
    }

    // The block's settings as the editor has them now.
    function take(key, name) {
        var block = BLOCKS[key], parts = {};
        Object.keys(block.parts).forEach(function (part) {
            var d = data(block.parts[part]);
            if (d) parts[part] = d.join('').toUpperCase();
        });
        return { format: 'estudio-gt block', version: 1, kind: block.kind, name: name, saved: today(), from: key, parts: parts };
    }

    // Puts saved settings into the block: into the editor's own copy of the patch, which shows
    // them, and to the unit. The block stays on or off as it was. Parts this editor doesn't
    // have the same size of are left as they are, and counted; so are an FX's sounds that
    // belong to a STOMPBOX in this patch.
    function put(key, saved) {
        var block = BLOCKS[key], written = 0, skipped = 0, linked = 0;
        Object.keys(saved.parts).forEach(function (part) {
            if (block.kind === 'fx' && (FX_TYPES[part] || []).some(function (t) { return stompbox(key, t); })) {
                linked++;
                return;
            }
            var bid = block.parts[part], now = bid && data(bid), hex = String(saved.parts[part]);
            if (!now || hex.length !== now.length * 2 || !/^([0-7][0-9A-Fa-f])+$/.test(hex)) {
                skipped++;
                return;
            }
            var bytes = hex.toUpperCase().match(/../g);
            if (part === 'main') bytes[0] = now[0];
            Parameter.setdata(bid, bytes);
            var b = Parameter.getblock(bid), addr = b.addr, at = 0, size;
            while ((size = b.size.shift()) !== undefined) {
                MIDIController.dt1(addr, bytes.slice(at, at + size).join(''));
                addr += size;
                at += size;
            }
            written++;
        });
        return { written: written, skipped: skipped, linked: linked };
    }

    // The ready-made blocks of a kind, as the list shows them: the name, what it's for, and the
    // type the unit would show.
    function readyMade(kind) {
        var all = window.$$readyBlocks;
        var units = (all && all.units[kind]) || [];
        return units.concat((all && all.blocks[kind]) || []).map(function (b, n) {
            var fx = kind === 'fx', at = fx ? 1 : 0;
            return {
                ready: true, unit: n < units.length, name: b[at], about: b[at + 1], set: b[at + 2], sound: fx ? b[0] : null,
                saved: fx ? all.fx[b[0]][1] : b[at + 2].Type || ''
            };
        });
    }

    // The editor's own description of a part: its settings' names, places, sizes and ranges.
    var map = null;
    function settings(bid) {
        map = map || new AddressMap().root;
        return bid.split('%').reduce(function (at, name) {
            var found = at.filter(function (b) { return b.name === name; })[0];
            if (!found) throw new Error('This editor doesn’t have this block.');
            return found.child;
        }, map);
    }

    // A part with the editor's default settings, except those given.
    function fill(bid, set, words) {
        var bytes = Parameter.getInitializedBlock(bid).data.slice(), known = settings(bid);
        var common = window.$$readyBlocks.words['*'];
        Object.keys(set).forEach(function (name) {
            var p = known.filter(function (k) { return k.name === name; })[0], v = set[name];
            if (p && typeof v === 'string') {
                var choices = (words && words[name]) || common[name] || [];
                v = Array.isArray(choices) ? choices.indexOf(v) : choices[v];
            }
            if (!p || typeof v !== 'number' || v < p.min || v > p.max) {
                throw new Error('This editor doesn’t have the setting ' + name + ' = ' + set[name] + '.');
            }
            v += p.ofs;
            var digits = p.size === INTEGER1x7 ? 0 : p.size === INTEGER2x4 ? 2 : p.size === INTEGER4x4 ? 4 : -1;
            if (digits < 0) throw new Error('This editor keeps the setting ' + name + ' in another way.');
            if (!digits) bytes[p.addr] = two(v);
            for (var i = 0; i < digits; i++) bytes[p.addr + i] = two((v >> (4 * (digits - 1 - i))) & 15);
        });
        return bytes.join('').toUpperCase();
    }

    function two(v) { return (v < 16 ? '0' : '') + v.toString(16); }

    // A ready-made block in the form saved ones have. An FX brings only its own sound: the
    // block's other sounds stay as they are.
    function make(key, entry) {
        var block = BLOCKS[key], all = window.$$readyBlocks, parts = {};
        if (block.kind === 'fx') {
            parts[entry.sound] = fill(block.parts[entry.sound], entry.set, all.words[entry.sound]);
            parts.main = fill(block.parts.main, { FxType: all.fx[entry.sound][0] });
        } else {
            Object.keys(block.parts).forEach(function (part) {
                parts[part] = fill(block.parts[part], part === 'main' ? entry.set : {}, all.words[block.kind]);
            });
        }
        return { kind: block.kind, name: entry.name, parts: parts };
    }

    // The library window. `chosen` is the line picked in the list: one of the person's blocks
    // or a ready-made one, which may have the same name.
    var view = null, current = null, chosen = null, armed = null, list = [];

    function el(tag, css, text) {
        var e = document.createElement(tag);
        if (css) e.style.cssText = css;
        if (text !== undefined) e.textContent = text;
        return e;
    }

    var BUTTON = 'height:28px;padding:0 14px;margin-left:8px;background:transparent;color:#fff;border:1px solid rgba(255,255,255,.64);border-radius:3px;font:12px sans-serif;cursor:pointer;';

    function build() {
        var shade = el('div', 'position:fixed;left:0;top:0;right:0;bottom:0;background:rgba(0,0,0,.6);z-index:100000;display:none;');
        var box = el('div', 'position:absolute;left:50%;top:50%;width:460px;margin-left:-230px;transform:translateY(-50%);background:#1a1c1f;border:1px solid rgba(255,255,255,.32);color:#fff;font:13px sans-serif;padding:18px;box-shadow:0 8px 32px rgba(0,0,0,.6);');
        var title = el('div', 'font-size:16px;margin-bottom:4px;');
        var where = el('div', 'color:rgba(255,255,255,.6);font-size:11px;margin-bottom:12px;');
        var items = el('div', 'height:260px;overflow-y:auto;border:1px solid rgba(255,255,255,.24);background:#121315;');
        var row = el('div', 'display:flex;margin-top:12px;');
        var name = el('input', 'flex:1;height:26px;background:#121315;color:#fff;border:1px solid rgba(255,255,255,.4);border-radius:3px;padding:0 8px;font:13px sans-serif;');
        name.placeholder = 'Name';
        name.maxLength = 60;
        var save = el('button', BUTTON, 'Save');
        row.appendChild(name);
        row.appendChild(save);
        var status = el('div', 'min-height:32px;margin-top:10px;color:rgba(255,255,255,.8);font-size:12px;white-space:pre-line;');
        var bottom = el('div', 'display:flex;justify-content:flex-end;margin-top:8px;');
        var folder = el('button', BUTTON + 'margin-left:0;margin-right:auto;', 'Open folder');
        var remove = el('button', BUTTON, 'Delete');
        var load = el('button', BUTTON + 'background:#246F84;', 'Load');
        var close = el('button', BUTTON, 'Close');
        [folder, remove, load, close].forEach(function (b) { bottom.appendChild(b); });
        [title, where, items, row, status, bottom].forEach(function (e) { box.appendChild(e); });
        shade.appendChild(box);
        document.body.appendChild(shade);

        // The editor listens for keys on the whole page; typing a name is not for it.
        ['keydown', 'keyup', 'keypress'].forEach(function (t) {
            shade.addEventListener(t, function (e) {
                e.stopPropagation();
                if (t === 'keydown' && e.key === 'Escape') hide();
                if (t === 'keydown' && e.key === 'Enter' && e.target === name) save.click();
            });
        });
        ['mousedown', 'mouseup', 'click', 'wheel', 'touchstart', 'touchend'].forEach(function (t) {
            shade.addEventListener(t, function (e) { e.stopPropagation(); });
        });
        shade.addEventListener('click', function (e) { if (e.target === shade) hide(); });
        name.addEventListener('input', function () { disarm(); });

        save.addEventListener('click', function () { act(function () { store(name.value); }); });
        load.addEventListener('click', function () { act(fetch); });
        remove.addEventListener('click', function () { act(erase); });
        folder.addEventListener('click', function () { act(function () { host('folder', [BLOCKS[current].kind]); }); });
        close.addEventListener('click', hide);

        view = { shade: shade, title: title, where: where, items: items, name: name, save: save, load: load, remove: remove, status: status };
    }

    function act(f) {
        try {
            f();
        } catch (e) {
            say(e.message);
        }
    }

    function say(text) { view.status.textContent = text || ''; }

    // A second press confirms what can't be undone.
    function disarm() {
        armed = null;
        view.save.textContent = 'Save';
        view.remove.textContent = 'Delete';
    }

    function show(key) {
        if (!view) build();
        current = key;
        chosen = null;
        disarm();
        say('');
        var block = BLOCKS[key];
        view.title.textContent = block.label + ' library';
        view.where.textContent = 'Saves this block’s settings on their own, to load into any ' + block.label.toLowerCase() + ' block of any patch.' +
            (readyMade(block.kind).length ? ' The ready-made ones are starting points: adjust them to your guitar.' : '');
        view.name.value = '';
        view.shade.style.display = 'block';
        refresh();
        view.name.focus();
        if (!connected()) say('Connect the GT-1000 to save or load a block.');
    }

    function hide() {
        if (view) view.shade.style.display = 'none';
        current = null;
    }

    function same(a, b) { return a !== null && b !== null && a.name === b.name && !a.ready === !b.ready; }

    function heading(text) {
        return el('div', 'padding:6px 10px 4px;color:rgba(255,255,255,.6);font-size:11px;background:#1f2226;', text);
    }

    function refresh() {
        var kind = BLOCKS[current].kind, mine = JSON.parse(host('list', [kind]) || '[]'), ready = readyMade(kind);
        list = mine.concat(ready);
        chosen = list.filter(function (b) { return same(b, chosen); })[0] || null;
        var items = view.items, top = items.scrollTop;
        items.textContent = '';
        if (ready.length) items.appendChild(heading('YOUR BLOCKS'));
        if (!mine.length) {
            items.appendChild(el('div', 'padding:10px;color:rgba(255,255,255,.5);', 'Nothing saved yet.'));
        }
        list.forEach(function (b, n) {
            if (b.ready && (n === mine.length || list[n - 1].unit !== b.unit)) {
                items.appendChild(heading(b.unit ? 'READY-MADE: LIKE REAL UNITS' : 'READY-MADE'));
            }
            var line = el('div', 'display:flex;padding:6px 10px;cursor:pointer;border-bottom:1px solid rgba(255,255,255,.08);' + (b === chosen ? 'background:#246F84;' : ''));
            line.appendChild(el('span', 'flex:1;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;', b.name));
            line.appendChild(el('span', 'color:rgba(255,255,255,.5);font-size:11px;margin-left:8px;', b.saved));
            line.addEventListener('click', function () {
                chosen = b;
                view.name.value = b.name;
                disarm();
                say(b.about);
                refresh();
            });
            line.addEventListener('dblclick', function () { act(fetch); });
            items.appendChild(line);
        });
        items.scrollTop = top;
        enable(view.load, chosen !== null);
        enable(view.remove, chosen !== null && !chosen.ready);
    }

    function enable(button, on) {
        button.disabled = !on;
        button.style.opacity = on ? '1' : '.4';
    }

    // Whether the block can be saved, or loaded with an FX of the type given.
    function ready(type) {
        if (!connected()) throw new Error('Connect the GT-1000 first.');
        if (stompbox(current, type)) {
            throw new Error((type === undefined ? 'This block' : 'This effect') + ' uses a STOMPBOX in this patch. Choose OFF in STOMPBOX → SELECT first, so the stompbox stays as it is.');
        }
    }

    function store(typed) {
        var name = String(typed).trim();
        if (!name) throw new Error('Type a name for the block.');
        ready();
        var block = JSON.stringify(take(current, name));
        var replace = armed === 'save:' + name;
        try {
            host('save', [BLOCKS[current].kind, name, block, replace]);
        } catch (e) {
            if (e.message !== 'exists') throw e;
            armed = 'save:' + name;
            view.save.textContent = 'Replace';
            say('There is already a block called “' + name + '”. Press Replace to save over it.');
            return;
        }
        disarm();
        chosen = { name: name };
        refresh();
        say('Saved “' + name + '”.');
    }

    function fetch() {
        if (chosen === null) throw new Error('Choose a block in the list.');
        ready(BLOCKS[current].kind === 'fx' ? null : undefined);
        var name = chosen.name;
        var saved = chosen.ready ? make(current, chosen) : JSON.parse(host('load', [BLOCKS[current].kind, name]));
        if (BLOCKS[current].kind === 'fx' && saved.parts.main) ready(parseInt(saved.parts.main.substr(2, 2), 16));
        var done = put(current, saved);
        if (!done.written) throw new Error('This editor couldn’t use any of the block’s settings.');
        say('Loaded “' + name + '” into this block. Write the patch to keep it.' +
            (done.skipped ? '\n' + done.skipped + ' part(s) of the file didn’t fit this editor and were left as they were.' : '') +
            (done.linked ? '\n' + done.linked + ' other effect(s) in this block use a STOMPBOX and were left as they were.' : ''));
    }

    function erase() {
        if (chosen === null || chosen.ready) throw new Error('Choose one of your blocks in the list.');
        var name = chosen.name;
        if (armed !== 'delete:' + name) {
            armed = 'delete:' + name;
            view.remove.textContent = 'Delete?';
            say('Press Delete? again to delete “' + name + '”.');
            return;
        }
        host('delete', [BLOCKS[current].kind, name]);
        chosen = null;
        disarm();
        refresh();
        say('Deleted “' + name + '”.');
    }

    // A LIBRARY button beside each block's STOMPBOX button, looking and turning off like it.
    function addButtons() {
        Object.keys(BLOCKS).forEach(function (key) {
            var stomp = document.getElementById(key + '-stompbox-select-box');
            if (!stomp || document.getElementById(key + '-block-library')) return;
            var b = el('div', 'position:absolute;right:122px;top:7px;width:80px;height:22px;line-height:22px;text-align:center;' +
                'color:#fff;border:1px solid rgba(255,255,255,.64);border-radius:3px;font-size:12px;cursor:pointer;', 'LIBRARY');
            b.id = key + '-block-library';
            b.title = 'Block library';
            function mirror() {
                var off = stomp.classList.contains('disabled');
                b.style.opacity = off ? '.5' : '1';
                b.style.pointerEvents = off ? 'none' : 'auto';
            }
            mirror();
            new MutationObserver(mirror).observe(stomp, { attributes: true, attributeFilter: ['class'] });
            b.addEventListener('click', function (e) {
                e.stopPropagation();
                act(function () { show(key); });
            });
            stomp.parentNode.insertBefore(b, stomp);
        });
    }

    // The editor builds its pages after it starts, and may build them again; the buttons go in
    // whenever they are missing.
    setInterval(function () {
        if (window.Parameter) addButtons();
    }, 1000);

    window.$$blockLibrary = { blocks: BLOCKS, take: take, put: put, readyMade: readyMade, make: make, show: show, hide: hide };
})();
