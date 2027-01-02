//! The command-line tool, `ffx2se-cli`. Run it without arguments for its commands.

use ffx2se_core::abilities;
use ffx2se_core::auto_build;
use ffx2se_core::compare::compare;
use ffx2se_core::fields::{self, character_name, CHARACTERS};
use ffx2se_core::format::{Platform, SaveFile};
use ffx2se_core::inventory::{self, Bag, ACCESSORIES, ITEMS};
use ffx2se_core::names;
use ffx2se_core::new_save;
use ffx2se_core::save::{CrcStatus, Save};
use ffx2se_core::stats;
use ffx2se_core::story::{self, points};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "\
ffx2se-cli <command> <file> [args] [-o <path>] [--force]

look:
  info <file>                      platform, checksum, party and progress
  verify <file>                    check the stored checksum
  fields <file> [text]             every field and its value, or those with the text in their name
  get <file> <field>               one field
  items <file>                     items and accessories
  dresspheres <file>               dresspheres and garment grids
  key-items <file>                 key items
  story <file> [seen|unseen]       the 525 scenes that count toward completion
  compare <before> <after>         everything that differs, with the address of what is unknown
  points <file>                    the 152 points of the story, and where the save is

change:
  set <file> <field> <value>       e.g. set ffx2_001 gil 50000
  item <file> <name> <count>       e.g. item ffx2_001 \"Phoenix Down\" 20 (0 removes it)
  accessory <file> <name> <count>
  dressphere <file> <name> <count>
  garment-grid <file> <name> <0|1>
  key-item <file> <name> <0|1>
  level <file> <who> <1 to 99>     the experience and stats follow
  learn <file> <who> <dressphere> [ability]   one ability with what it needs, or all of them
  scene <file> <id> <0|1>          mark a scene as unseen or seen; `story` lists the ids
  skip <file> <point> [build]      move to a point of the story, and with build raise the party to it
  auto-build <file>                raise the party to the point where the save is; nothing goes down
  new-game-plus <file> -o <path>   the same party back at the start
  convert <file> <pc|switch> -o <path>

make:
  new <file>                       a new save at the first point of the story

A change is written to the file itself, and its original is kept as <file>.bak. With -o it goes to
another file instead. --force changes a save whose checksum doesn't match, and lets -o replace a file.";

struct Args {
    pos: Vec<String>,
    out: Option<PathBuf>,
    force: bool,
}

fn parse_args() -> Result<Args, String> {
    let mut a = Args { pos: Vec::new(), out: None, force: false };
    let mut it = std::env::args().skip(1);
    while let Some(s) = it.next() {
        match s.as_str() {
            "-o" => a.out = Some(it.next().ok_or("-o needs a path")?.into()),
            "--force" => a.force = true,
            _ if s.starts_with("--") => return Err(format!("unknown option {s}")),
            _ => a.pos.push(s),
        }
    }
    Ok(a)
}

fn index_of(list: &[&str], name: &str) -> Result<usize, String> {
    list.iter().position(|n| n.eq_ignore_ascii_case(name)).ok_or_else(|| format!("nothing is called '{name}'"))
}

fn count(s: &str) -> Result<u8, String> {
    s.parse().map_err(|_| format!("bad count '{s}'"))
}

fn on_off(s: &str) -> Result<bool, String> {
    match s {
        "1" => Ok(true),
        "0" => Ok(false),
        _ => Err(format!("expected 0 or 1, got '{s}'")),
    }
}

fn crc_line(save: &Save) -> String {
    match save.crc_status() {
        CrcStatus::Valid(c) => format!("valid ({c:04X})"),
        CrcStatus::Mismatch { stored: (a, b), computed } => {
            format!("MISMATCH: stored {a:04X} and {b:04X}, should be {computed:04X}")
        }
    }
}

fn info(file: &SaveFile) -> Result<(), String> {
    let s = &file.save;
    let get = |name: &str| fields::find(name)?.read(s);
    println!("platform   {}", file.platform().name());
    println!("checksum   {}", crc_line(s));
    let time: u32 = s.uint(fields::find("play_time_seconds")?.offset, 4)?;
    println!("play time  {}:{:02}:{:02}", time / 3600, time / 60 % 60, time % 60);
    println!("gil        {}", get("gil")?);
    println!("battles    {}", get("battles")?);
    println!("completion {}% ({} of {} scenes)", story::percent(s)?, story::seen_count(s)?, story::SCENES.len());
    for (i, who) in CHARACTERS.iter().enumerate() {
        let get = |name: &str| get(&format!("{}_{name}", who.to_lowercase()));
        let job = s.u8(fields::find(&format!("{}_dressphere", who.to_lowercase()))?.offset)? as u32;
        println!(
            "{:<10} level {}, {}, HP {}/{}, MP {}/{}",
            character_name(s, i)?,
            get("level")?,
            names::worn_dressphere(0x5000 + job).unwrap_or("unknown dressphere"),
            get("hp")?,
            get("max_hp")?,
            get("mp")?,
            get("max_mp")?
        );
    }
    Ok(())
}

fn list_bag(title: &str, bag: &Bag, save: &Save) -> Result<(), String> {
    println!("{title}:");
    for (i, n) in bag.list(save)? {
        println!("  {n:>3}  {}", bag.names[i]);
    }
    Ok(())
}

/// Commands that only read. Returns false if `cmd` isn't one.
fn look(cmd: &str, args: &[&str], file: &SaveFile) -> Result<bool, String> {
    let s = &file.save;
    match (cmd, args) {
        ("info", []) => info(file)?,
        ("verify", []) => {
            println!("{}", crc_line(s));
            if !matches!(s.crc_status(), CrcStatus::Valid(_)) {
                return Err("the checksum doesn't match".into());
            }
        }
        ("fields", [] | [_]) => {
            for f in fields::all().iter().filter(|f| args.first().is_none_or(|t| f.name.contains(t))) {
                let note = if f.note.is_empty() { String::new() } else { format!("  ({})", f.note) };
                println!("{:#07x}  {} = {}{note}", f.offset, f.name, f.read(s)?);
            }
        }
        ("get", [name]) => println!("{}", fields::find(name)?.read(s)?),
        ("items", []) => {
            list_bag("Items", &ITEMS, s)?;
            list_bag("Accessories", &ACCESSORIES, s)?;
        }
        ("dresspheres", []) => {
            println!("Dresspheres:");
            for (i, name) in names::DRESSPHERES.iter().enumerate() {
                let n = inventory::dressphere(s, i)?;
                if n > 0 {
                    println!("  {n:>3}  {name}");
                }
            }
            println!("Garment grids:");
            for (i, name) in names::GARMENT_GRIDS.iter().enumerate() {
                if inventory::garment_grid(s, i)? {
                    println!("       {name}");
                }
            }
        }
        ("key-items", []) => {
            for (i, name) in names::KEY_ITEMS.iter().enumerate() {
                if inventory::key_item(s, i)? {
                    println!("{name}");
                }
            }
        }
        ("story", [] | ["seen" | "unseen"]) => {
            for (i, scene) in story::SCENES.iter().enumerate() {
                let seen = scene.seen(s)?;
                if args.first().is_none_or(|want| (*want == "seen") == seen) {
                    let mark = if seen { 'x' } else { ' ' };
                    println!("{:>3} [{mark}] ch{} {}: {}", i + 1, scene.chapter, scene.place, scene.text);
                }
            }
        }
        ("compare", [other]) => {
            let c = compare(s, &SaveFile::open(Path::new(other))?.save)?;
            print!("{}", if c.is_empty() { "no differences\n".into() } else { c.text() });
        }
        ("points", []) => {
            let here = points::closest(s).filter(|_| !points::is_before_first(s));
            for (i, p) in points::all().iter().enumerate() {
                let mark = if here == Some(i) { '>' } else { ' ' };
                let place = if p.spoiler { "(a spoiler)" } else { p.place() };
                let levels = auto_build::goal(p).levels.map(|l| l.to_string()).join("/");
                println!("{mark} {:>3}  ch{}  level {levels:<8}  {place}", p.number, p.chapter);
            }
        }
        _ => return Ok(false),
    }
    Ok(true)
}

fn point(number: &str) -> Result<&'static points::Point, String> {
    let found = number.parse().ok().and_then(|n: u8| points::all().iter().find(|p| p.number == n));
    found.ok_or_else(|| format!("no point '{number}'. `points` lists them"))
}

fn build(s: &mut Save, point: &points::Point) -> Result<(), String> {
    let added = auto_build::apply(s, point)?;
    if added.is_empty() {
        println!("the party is already up to point {}", point.number);
    }
    for (who, name) in CHARACTERS.iter().enumerate() {
        if let Some((from, to)) = added.levels[who] {
            println!("{name}: level {from} to {to}");
        }
        if added.points[who] > 0 {
            println!("{name}: {} AP, learned {}", added.points[who], added.learned[who].join(", "));
        }
    }
    println!(
        "{} gil, {} kinds of items, {} dresspheres, {} garment grids and {} accessories added",
        added.gil,
        added.items.len(),
        added.spheres.len(),
        added.grids.len(),
        added.accessories.len()
    );
    Ok(())
}

/// Commands that change the save. Returns false if `cmd` isn't one.
fn change(cmd: &str, args: &[&str], s: &mut Save) -> Result<bool, String> {
    match (cmd, args) {
        ("set", [name, value]) => {
            let f = fields::find(name)?;
            f.write(s, f.parse(value)?)?;
        }
        ("item", [name, n]) => ITEMS.set(s, index_of(ITEMS.names, name)?, count(n)?)?,
        ("accessory", [name, n]) => ACCESSORIES.set(s, index_of(ACCESSORIES.names, name)?, count(n)?)?,
        ("dressphere", [name, n]) => inventory::set_dressphere(s, index_of(&names::DRESSPHERES, name)?, count(n)?)?,
        ("garment-grid", [name, on]) => {
            inventory::set_garment_grid(s, index_of(&names::GARMENT_GRIDS, name)?, on_off(on)?)?
        }
        ("key-item", [name, on]) => inventory::set_key_item(s, index_of(&names::KEY_ITEMS, name)?, on_off(on)?)?,
        ("level", [who, level]) => {
            let level = level.parse().map_err(|_| format!("bad level '{level}'"))?;
            stats::set_level(s, index_of(&CHARACTERS, who)?, level)?;
        }
        ("learn", [who, sphere, ability @ ..]) if ability.len() < 2 => {
            let (who, sphere) = (index_of(&CHARACTERS, who)?, index_of(&names::DRESSPHERES, sphere)?);
            if !abilities::spheres(who).any(|s| s == sphere) {
                return Err(format!("{} can't wear {}", CHARACTERS[who], names::DRESSPHERES[sphere]));
            }
            match ability {
                [name] => {
                    let ids = abilities::LESSONS[sphere].iter().map(|l| l.ability);
                    let id = ids.filter_map(abilities::ability).find(|a| a.name.eq_ignore_ascii_case(name));
                    let id = id.ok_or_else(|| format!("{} has no '{name}'", names::DRESSPHERES[sphere]))?.id;
                    abilities::learn(s, who, sphere, id)?;
                }
                _ => abilities::master(s, who, sphere)?,
            }
        }
        ("scene", [id, on]) => {
            let i = id.parse::<usize>().ok().and_then(|i| i.checked_sub(1));
            let scene = i.and_then(|i| story::SCENES.get(i)).ok_or_else(|| format!("no scene '{id}'"))?;
            scene.set_seen(s, on_off(on)?)?;
        }
        ("skip", [to]) => point(to)?.apply(s)?,
        ("skip", [to, "build"]) => {
            let point = point(to)?;
            point.apply(s)?;
            build(s, point)?;
        }
        ("auto-build", []) => {
            let here = points::closest(s).ok_or("the save has finished the story, so there is no point to go by")?;
            build(s, &points::all()[here])?;
        }
        _ => return Ok(false),
    }
    Ok(true)
}

fn write(file: &SaveFile, path: &Path) -> Result<(), String> {
    if let Some(bak) = file.write(path)? {
        println!("kept the original as {}", bak.display());
    }
    println!("wrote {}", path.display());
    Ok(())
}

fn run() -> Result<(), String> {
    let a = parse_args()?;
    let pos: Vec<&str> = a.pos.iter().map(String::as_str).collect();
    let [cmd, path, args @ ..] = pos.as_slice() else {
        println!("{USAGE}");
        return Ok(());
    };
    let path = Path::new(path);
    if let ("new", []) = (*cmd, args) {
        new_save::write_new(path, &SaveFile::for_pc(new_save::create()?))?;
        println!("wrote {}", path.display());
        return Ok(());
    }
    let mut file = SaveFile::open(path)?;
    if look(cmd, args, &file)? {
        return Ok(());
    }
    if !a.force {
        if !matches!(file.save.crc_status(), CrcStatus::Valid(_)) {
            return Err("the checksum doesn't match, so the save may be damaged. --force changes it anyway".into());
        }
        if let Some(o) = a.out.as_deref().filter(|o| o.exists()) {
            return Err(format!("{} exists. --force replaces it", o.display()));
        }
    }
    if let ("convert", [to]) = (*cmd, args) {
        let to = Platform::parse(to).ok_or_else(|| format!("unknown platform '{to}'"))?;
        let out = a.out.ok_or("convert needs -o <path>")?;
        return write(&file.convert(to), &out);
    }
    if let ("new-game-plus", []) = (*cmd, args) {
        let out = a.out.ok_or("new-game-plus needs -o <path>")?;
        file.save = new_save::plus(&file.save)?;
        return write(&file, &out);
    }
    if !change(cmd, args, &mut file.save)? {
        return Err(format!(
            "can't make sense of '{cmd}' with {} argument(s). Run without arguments for help",
            args.len()
        ));
    }
    write(&file, a.out.as_deref().unwrap_or(path))
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
