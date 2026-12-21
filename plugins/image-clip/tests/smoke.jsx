// Run in a separate empty AE 2025 process with -m -noui -r.
(function () {
    if (!/^25\./.test(app.version) || app.project.file || app.project.numItems) {
        throw new Error("Requires an empty After Effects 2025 project.");
    }
    var root = File($.fileName).parent.parent.parent.parent;
    var dir = new Folder(root.fsName + "/target/image-clip-smoke");
    dir.create();
    var report = new File(dir.fsName + "/report.txt");
    function log(s) {
        report.open("a"); report.writeln(s); report.close();
    }
    function find(group, name) {
        for (var i = 1; i <= group.numProperties; ++i) {
            var p = group.property(i);
            if (p.name.replace(/ \((px|%)\)$/, "") === name) { return p; }
            if (p.numProperties) {
                var found = find(p, name);
                if (found) { return found; }
            }
        }
        return null;
    }
    function save(comp, name, time) {
        var png = new File(dir.fsName + "/" + name + ".png");
        if (png.exists && !png.remove()) { throw new Error("Cannot replace " + name); }
        // AE can finish writing asynchronously. Check the files after AE exits.
        comp.saveFrameToPng(time || 0, png);
    }
    app.beginSuppressDialogs();
    try {
        report.open("w"); report.writeln("AE " + app.version); report.close();
        var source = app.project.items.addComp("Stripes", 80, 40, 1, 1, 30);
        var colors = [[1,0,0],[0,1,0],[0,0,1],[1,1,0]];
        for (var i = 0; i < 4; ++i) {
            var bar = source.layers.addSolid(colors[i], "Stripe " + i, 20, 40, 1, 1);
            bar.transform.position.setValue([10 + i*20,20]);
        }
        var cases = [
            ["identity", {}],
            ["mixed", {"Width Units":1, Width:24, Height:50}],
            ["edges", {"Separate Width":1, "Width Units":1, Left:12, Right:4,
                "Separate Height":1, Top:25, Bottom:10}],
            ["centered", {"Separate Width":1, Left:50, Recenter:1}],
            ["outside", {Width:-50, "Enable Height":0}],
            ["zero", {Width:0, "Feather":5}],
            ["half", {Width:0, "Half at Zero (Width)":1}],
            ["top", {"Enable Width":0, Height:0, "Half at Zero (Height)":1, Center:[40,12]}],
            ["angled", {"Enable Width":0, Height:0, "Half at Zero (Height)":1, Angle:35}],
            ["hard", {"Enable Width":0, Height:0, "Half at Zero (Height)":1, Angle:35, "Anti-alias":0}],
            ["feather", {Width:50, "Feather":8}]
        ];
        for (var d = 0; d < 3; ++d) {
            var depth = [8,16,32][d];
            app.project.bitsPerChannel = depth;
            save(source, "baseline-" + depth);
            for (var j = 0; j < cases.length; ++j) {
                var name = cases[j][0] + "-" + depth;
                var comp = app.project.items.addComp(name, 80, 40, 1, 1, 30);
                var layer = comp.layers.add(source);
                var effect = layer.property("ADBE Effect Parade").addProperty("ImageClip");
                var values = cases[j][1];
                for (var key in values) {
                    var prop = find(effect, key);
                    if (!prop) { throw new Error("Missing control: " + key); }
                    prop.setValue(values[key]);
                }
                save(comp, name);
                if (depth === 8 && j === 1) {
                    comp.resolutionFactor = [2,2];
                    save(comp, "reduced");
                    comp.resolutionFactor = [1,1];
                    var width = find(effect, "Width");
                    width.setValueAtTime(0, 24);
                    width.setValueAtTime(0.5, 0);
                    save(comp, "key-zero", 0.5);
                    find(effect, "Half at Zero (Width)").setValue(1);
                    save(comp, "key-half", 0.5);
                    find(effect, "Enable Width").setValue(0);
                    save(comp, "disabled", 0.5);
                    find(effect, "Enable Width").setValue(1);
                    find(effect, "Separate Width").setValue(1);
                    save(comp, "separate-zero", 0.5);
                    find(effect, "Separate Width").setValue(0);
                    save(comp, "restored", 0.5);
                }
            }
            log("Rendered " + depth + " bpc");
        }
        app.project.save(new File(dir.fsName + "/image-clip.aep"));
        log("PASS");
    } catch (e) {
        log("FAIL " + e.toString() + " line " + e.line);
    } finally {
        app.project.close(CloseOptions.DO_NOT_SAVE_CHANGES);
        app.endSuppressDialogs(false);
        app.quit();
    }
}());
