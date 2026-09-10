use a3_preset_parser::Preset;
use fs_err as fs;
use zip::read::ZipArchive;

use std::io::prelude::*;



#[test]
fn main() {
  let samples_file = fs::File::open("./tests/samples.zip").expect("failed to load samples file");
  let mut samples_zip = ZipArchive::new(samples_file).expect("failed to read samples zip");

  for i in 0..samples_zip.len() {
    let mut sample_file = samples_zip.by_index(i).expect("unreachable");

    let mut sample_file_buf = String::new();
    sample_file.read_to_string(&mut sample_file_buf)
      .expect("failed to read samples zip entry contents");
    sample_file_buf.parse::<Preset>()
      .expect("failed to parse samples zip entry contents");
  };
}
