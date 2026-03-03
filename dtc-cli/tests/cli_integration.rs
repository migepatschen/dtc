use assert_cmd::cargo;
use predicates::prelude::*;
use std::fs;
use std::io::Write;
use tempfile::NamedTempFile;

// Local normalization helper matching the CLI canonical normalization (ASCII uppercase,
// map Ä/ä->AE, Ö/ö->OE, Ü/ü->UE, ß->SS, keep digits, drop others).
fn normalize_for_test(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            'Ä' | 'ä' => out.push_str("AE"),
            'Ö' | 'ö' => out.push_str("OE"),
            'Ü' | 'ü' => out.push_str("UE"),
            'ß' => out.push_str("SS"),
            c if c.is_ascii_alphabetic() => out.push(c.to_ascii_uppercase()),
            c if c.is_ascii_digit() => out.push(c),
            _ => {}
        }
    }
    out
}

#[test]
fn encrypt_decrypt_roundtrip_with_pad() {
    let txt = "Übermäßige Öltröpfchen sprühen plötzlich süßlich über großzügig glänzende große Füße.";
    let key1 = "Dampfmaschine";
    let key2 = "Gullydeckel";
    // Encrypt a short message
    let mut cmd = cargo::cargo_bin_cmd!("dtc-cli");
    cmd.args([
        "--mode",
        "encrypt",
        "-k",
        key1,
        "-K",
        key2,
        "-t",
        txt,
    ]);
    let assert = cmd.assert();
    let output = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    assert.success();
    let ciphertext = output.trim().to_string();
    assert!(!ciphertext.is_empty());

    // Now decrypt
    let mut cmd2 = cargo::cargo_bin_cmd!("dtc-cli");
    cmd2.args([
        "--mode",
        "decrypt",
        "-k",
        key1,
        "-K",
        key2,
        "-t",
        &ciphertext,
    ]);
    cmd2.assert()
        .success()
        .stdout(predicate::str::contains("UEBERMAESSIGEOELTROEPFCHENSPRUEHENPLOETZLICHSUESSLICHUEBERGROSSZUEGIGGLAENZENDEGROSSEFUESSE"));
}

#[test]
fn custom_pad_char_and_no_pad() {
    // Use pad char 'Q'
    let mut cmd = cargo::cargo_bin_cmd!("dtc-cli");
    cmd.args([
        "--mode",
        "encrypt",
        "-k",
        "zebra",
        "-K",
        "cargo",
        "-t",
        "HELLO",
        "--pad-char",
        "Q",
    ]);
    cmd.assert().success();

    // No-pad roundtrip
    let txt = "HALLODASHIERISTEINLANGERBEISPIELTEXTUMDASVERFAHRENZUZEIGEN";
    let key1 = "NOTEBOOK";
    let key2 = "DECKEL";
    let mut cmd2 = cargo::cargo_bin_cmd!("dtc-cli");
    cmd2.args([
        "--mode", "encrypt", "-k", key1, "-K", key2, "-t", txt, "--no-pad",
    ]);
    let assert = cmd2.assert().success();
    let out = assert.get_output().stdout.clone();
    let ct = String::from_utf8(out).unwrap();

    // decrypt
    let mut cmd3 = cargo::cargo_bin_cmd!("dtc-cli");
    cmd3.args(["--mode", "decrypt", "-k", key1, "-K", key2, "-t", ct.trim()]);
    // The CLI normalizes plaintext to uppercase for encryption, so expect uppercase on decrypt roundtrip
    cmd3.assert()
        .success()
        .stdout(predicate::str::contains(txt));
}

#[test]
fn stdin_text_and_prompt_keys() {
    // Provide text via stdin and keys via args
    let mut cmd = cargo::cargo_bin_cmd!("dtc-cli");
    cmd.args(["--mode", "encrypt", "-k", "zebra", "-K", "cargo"]);
    cmd.write_stdin("attack at dawn");
    let assert = cmd.assert().success();
    let ct = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    let ciphertext = ct.trim().to_string();
    assert!(!ciphertext.is_empty());

    // decrypt and check normalized plaintext
    let mut cmd2 = cargo::cargo_bin_cmd!("dtc-cli");
    cmd2.args([
        "--mode",
        "decrypt",
        "-k",
        "zebra",
        "-K",
        "cargo",
        "-t",
        &ciphertext,
    ]);
    let expected = normalize_for_test("attack at dawn");
    cmd2.assert()
        .success()
        .stdout(predicate::str::contains(expected));
}

#[test]
fn input_file_and_default_output() {
    // Create a temp input file
    let mut tmp = NamedTempFile::new().expect("create temp file");
    writeln!(tmp, "HELLO WORLD").expect("write temp file");
    let input_path = tmp.path().to_str().unwrap().to_string();

    // Run encrypt with input file; expect an output file with _output.txt
    let mut cmd = cargo::cargo_bin_cmd!("dtc-cli");
    cmd.args([
        "--mode",
        "encrypt",
        "-k",
        "zebra",
        "-K",
        "cargo",
        "-i",
        &input_path,
    ]);
    cmd.assert().success();

    // Check default output file exists
    let default_out = format!(
        "{}_output.txt",
        tmp.path().file_stem().unwrap().to_str().unwrap()
    );
    let out_path = tmp.path().parent().unwrap().join(default_out);
    let out_str = fs::read_to_string(&out_path).expect("read output file");
    assert!(!out_str.trim().is_empty());

    // Clean up
    let _ = fs::remove_file(out_path);
}

#[test]
fn input_file_and_custom_output() {
    // Create a temp input file
    let mut tmp = NamedTempFile::new().expect("create temp file");
    writeln!(tmp, "HELLO WORLD").expect("write temp file");
    let input_path = tmp.path().to_str().unwrap().to_string();

    // Create a temp output path
    let out_temp = NamedTempFile::new().expect("create out temp");
    let out_path = out_temp.path().to_str().unwrap().to_string();
    // remove the file so program can create it
    let _ = fs::remove_file(&out_path);

    let mut cmd = cargo::cargo_bin_cmd!("dtc-cli");
    cmd.args([
        "--mode",
        "encrypt",
        "-k",
        "zebra",
        "-K",
        "cargo",
        "-i",
        &input_path,
        "-o",
        &out_path,
    ]);
    cmd.assert().success();

    let out_str = fs::read_to_string(&out_path).expect("read output file");
    assert!(!out_str.trim().is_empty());

    // Clean up
    let _ = fs::remove_file(&out_path);
}

#[test]
fn file_encrypt_decrypt() {
    let txt = "Fest gemauert in der Erden Steht die Form, aus Lehm gebrannt. \
    Heute muß die Glocke werden, Frisch, Gesellen! seid zur Hand. \
    Von der Stirne heiß Rinnen muß der Schweiß, \
    Soll das Werk den Meister loben, Doch der Segen kommt von oben. \
    Zum Werke, das wir ernst bereiten, Geziemt sich wohl ein ernstes Wort; \
    Wenn gute Reden sie begleiten, Dann fließt die Arbeit munter fort. \
    So laßt uns jetzt mit Fleiß betrachten, Was durch die schwache Kraft entspringt, \
    Den schlechten Mann muß man verachten, Der nie bedacht, was er vollbringt. \
    Das ist ja, was den Menschen zieret Und dazu ward ihm der Verstand, \
    Daß er im innern Herzen spüret, Was er erschafft mit seiner Hand. \
    Nehmet Holz vom Fichtenstamme, Doch recht trocken laßt es sein, \
    Daß die eingepreßte Flamme Schlage zu dem Schwalch hinein. \
    Kocht des Kupfers Brei, Schnell das Zinn herbei, \
    Daß die zähe Glockenspeise Fließe nach der rechten Weise. \
    Was in des Dammes tiefer Grube Die Hand mit Feuers Hilfe baut, \
    Hoch auf des Turmes Glockenstube Da wird es von uns zeugen laut. \
    Noch dauern wirds in späten Tagen Und rühren vieler Menschen Ohr, \
    Und wird mit dem Betrübten klagen, Und stimmen zu der Andacht Chor. \
    Was unten tief dem Erdensohne Das wechselnde Verhängnis bringt, \
    Das schlägt an die metallne Krone, Die es erbaulich weiter klingt.";

    // Create a temp input file
    let mut tmp = NamedTempFile::new().expect("create temp file");
    writeln!(tmp, "{}", txt).expect("write temp file");
    let input_path = tmp.path().to_str().unwrap().to_string();

    // Run encrypt with input file; expect an output file with _output.txt
    let mut cmd = cargo::cargo_bin_cmd!("dtc-cli");
    cmd.args([
        "--mode",
        "encrypt",
        "-k",
        "DASISTEINTEST",
        "-K",
        "AUCHDASHIER",
        "-i",
        &input_path,
    ]);
    cmd.assert().success();

    // Check default output file exists (this is the ciphertext file)
    let default_out = format!(
        "{}_output.txt",
        tmp.path().file_stem().unwrap().to_str().unwrap()
    );
    let out_path = tmp.path().parent().unwrap().join(default_out);
    let out_str = fs::read_to_string(&out_path).expect("read output file");
    assert!(!out_str.trim().is_empty());

    // Now decrypt the output (ciphertext) file; this will write a decrypted file next to it
    let mut cmd2 = cargo::cargo_bin_cmd!("dtc-cli");
    cmd2.args([
        "--mode",
        "decrypt",
        "-k",
        "DASISTEINTEST",
        "-K",
        "AUCHDASHIER",
        "-i",
        out_path.to_str().unwrap(),
    ]);
    cmd2.assert().success();

    // Compute decrypted output path and read it
    let decrypted_default_out = format!(
        "{}_output.txt",
        out_path.file_stem().unwrap().to_str().unwrap()
    );
    let decrypted_out_path = out_path.parent().unwrap().join(decrypted_default_out);
    let decrypted = fs::read_to_string(&decrypted_out_path).expect("read decrypted output file");

    // Compare trimmed equality to the original text (normalized)
    let expected = normalize_for_test(txt);
    assert_eq!(decrypted.trim(), expected.trim());

    // Clean up
    let _ = fs::remove_file(out_path);
    let _ = fs::remove_file(decrypted_out_path);
}
