use std::ops::Deref;

use dasp_rs::{
    io::Decoder,
    pitch::{self, TuningError},
};

use crate::frontend::{EMPTY_INITIAL_VAL, LEXEME_SPACE_FZ};

pub const EOF_VAL: u32 = u32::MAX;

#[derive(Debug)]
pub struct SrcCodeIter {
    source_code: Vec<u32>,
    current_fz_index: isize,
}

impl Iterator for SrcCodeIter {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            // we start looking for the next one
            self.current_fz_index += 1;

            if let Some(current_fz) = self.source_code.get(self.current_fz_index as usize) {
                if *current_fz == LEXEME_SPACE_FZ {
                    continue;
                }
                return Some(*current_fz);
            }
            return None;
        }
    }
}

pub fn new_src_code_iter(lexemes: Vec<u32>) -> SrcCodeIter {
    SrcCodeIter {
        source_code: lexemes,
        current_fz_index: -1,
    }
}

/// get's the frecuency in the period of the frame_length place in the dsp_rs 'pyinBuilder'methods,
/// then collapses without any 0.0 (which are values that we won't use) or above them.
///
/// Besides that we collapse any similar same frecuency as neighboars cause it will be take as 'noise'.
// (haha, noise music LMAO)
pub fn parse_mp3_to_frecuency_array(src_path: &str) -> Result<SrcCodeIter, TuningError> {
    let audio = Decoder::new(src_path).mono().load().unwrap();

    let mut init_vector = vec![EMPTY_INITIAL_VAL as f32];

    let mut raw_pitches = pitch::pyin(&audio.samples, 261., 522.)
        .sample_rate(audio.sample_rate)
        .frame_length(1024)
        .hop_length(254)
        .compute()?;

    // adding the initial value for the iterator start consuming one after
    init_vector.append(&mut raw_pitches);

    let mut pitches_without_zeros = init_vector.iter().filter(|pitch| **pitch > 0.0).peekable();

    let mut actual_pitch = **pitches_without_zeros.peek().unwrap();

    let mut pitches_without_noise = pitches_without_zeros
        .filter(|pitch| {
            let checking = (actual_pitch - **pitch) != 0.0;

            actual_pitch = (**pitch).clone();

            checking
        })
        .collect::<Vec<&f32>>()
        .iter()
        .map(|pitch| (**pitch).ceil() as u32)
        .collect::<Vec<u32>>();

    // adding the eof val
    pitches_without_noise.push(EOF_VAL);

    Ok(new_src_code_iter(pitches_without_noise))
}
