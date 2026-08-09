//! Content hashing: exact (BLAKE3) and perceptual (difference hash).

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

/// How much of the head and tail we read for the cheap pre-check.
const SAMPLE: usize = 4096;

/// Files at or below this size are hashed in full straight away -- seeking
/// twice to sample 8 KiB of a 12 KiB file costs more than just reading it.
const SAMPLE_THRESHOLD: u64 = 3 * SAMPLE as u64;

/// A cheap fingerprint from the first and last few KiB plus the length.
///
/// This is the middle stage of the three-stage funnel (size -> sample -> full
/// hash). Real-world duplicate candidates that share a size but differ in
/// content almost always differ in their header, so this discards the bulk of
/// false pairs after reading 8 KiB instead of the whole file.
pub fn sample_hash(path: &Path, size: u64) -> std::io::Result<[u8; 32]> {
    let mut file = File::open(path)?;
    let mut hasher = blake3::Hasher::new();
    hasher.update(&size.to_le_bytes());

    if size <= SAMPLE_THRESHOLD {
        let mut buf = Vec::with_capacity(size as usize);
        file.read_to_end(&mut buf)?;
        hasher.update(&buf);
    } else {
        let mut head = [0u8; SAMPLE];
        file.read_exact(&mut head)?;
        hasher.update(&head);

        let mut tail = [0u8; SAMPLE];
        file.seek(SeekFrom::End(-(SAMPLE as i64)))?;
        file.read_exact(&mut tail)?;
        hasher.update(&tail);
    }

    Ok(*hasher.finalize().as_bytes())
}

/// Full-content BLAKE3 digest.
pub fn full_hash(path: &Path) -> std::io::Result<[u8; 32]> {
    let mut file = File::open(path)?;
    let mut hasher = blake3::Hasher::new();
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let read = file.read(&mut buf)?;
        if read == 0 {
            break;
        }
        hasher.update(&buf[..read]);
    }
    Ok(*hasher.finalize().as_bytes())
}

/// Image formats we can decode for perceptual hashing.
pub const IMAGE_EXTS: &[&str] = &["jpg", "jpeg", "png", "gif", "bmp", "tif", "tiff", "webp"];

pub fn is_image(ext: &str) -> bool {
    IMAGE_EXTS.contains(&ext)
}

/// 64-bit difference hash (dHash).
///
/// The image is reduced to 9x8 greyscale and each pixel is compared with its
/// right-hand neighbour, giving 64 bits describing the direction of brightness
/// gradients. That survives re-encoding, rescaling and mild colour shifts,
/// which is exactly the "same photo saved twice" case an exact hash misses.
pub fn perceptual_hash(path: &Path) -> Result<u64, String> {
    let img = image::open(path).map_err(|e| e.to_string())?;
    let small = img
        .resize_exact(9, 8, image::imageops::FilterType::Triangle)
        .to_luma8();

    let mut hash = 0u64;
    let mut bit = 0;
    for y in 0..8 {
        for x in 0..8 {
            let left = small.get_pixel(x, y).0[0];
            let right = small.get_pixel(x + 1, y).0[0];
            if left > right {
                hash |= 1 << bit;
            }
            bit += 1;
        }
    }
    Ok(hash)
}

/// Number of differing bits between two perceptual hashes.
pub fn hamming(a: u64, b: u64) -> u32 {
    (a ^ b).count_ones()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn identical_content_hashes_match_and_differ_otherwise() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.bin");
        let b = dir.path().join("b.bin");
        let c = dir.path().join("c.bin");
        std::fs::write(&a, vec![7u8; 100_000]).unwrap();
        std::fs::write(&b, vec![7u8; 100_000]).unwrap();
        let mut different = vec![7u8; 100_000];
        different[50_000] = 9;
        std::fs::write(&c, &different).unwrap();

        assert_eq!(full_hash(&a).unwrap(), full_hash(&b).unwrap());
        assert_ne!(full_hash(&a).unwrap(), full_hash(&c).unwrap());
    }

    #[test]
    fn sample_hash_reads_head_and_tail_of_large_files() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.bin");
        let b = dir.path().join("b.bin");

        // Same length, same head, different tail: the sample must catch it.
        let mut f = File::create(&a).unwrap();
        f.write_all(&vec![1u8; 100_000]).unwrap();
        drop(f);

        let mut data = vec![1u8; 100_000];
        let len = data.len();
        data[len - 10] = 2;
        std::fs::write(&b, &data).unwrap();

        let ha = sample_hash(&a, 100_000).unwrap();
        let hb = sample_hash(&b, 100_000).unwrap();
        assert_ne!(ha, hb);
    }

    #[test]
    fn sample_hash_handles_files_smaller_than_the_window() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("tiny.txt");
        std::fs::write(&a, b"hi").unwrap();
        assert!(sample_hash(&a, 2).is_ok());
    }

    #[test]
    fn hamming_counts_differing_bits() {
        assert_eq!(hamming(0b1010, 0b1010), 0);
        assert_eq!(hamming(0b1010, 0b1000), 1);
        assert_eq!(hamming(u64::MAX, 0), 64);
    }
}
