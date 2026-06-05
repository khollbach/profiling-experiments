use std::cmp::min;

fn main() {
    let m = 1024 * 1024;
    let g = 1024 * m; // ~3.5 s
    // let n = 16 * m; // ~0.1 s
    let n = g;

    let mut input = Vec::with_capacity(n);
    while input.len() < n {
        let alice = include_bytes!("../alice29.txt");
        let chunk_len = min(alice.len(), n - input.len());
        input.extend_from_slice(&alice[..chunk_len]);
    }

    // {
    //     snippy::compress(&input);

    //     let mut compressed = vec![0; snap::raw::max_compress_len(n)];
    //     let len = snap::raw::Encoder::new()
    //         .compress(&input, &mut compressed)
    //         .unwrap();
    //     compressed.truncate(len);
    // }

    {
        let mut compressed_input = vec![0; n * 2];
        let len = snap::raw::Encoder::new()
            .compress(&input, &mut compressed_input)
            .unwrap();
        compressed_input.truncate(len);

        snippy::decompress(&compressed_input).unwrap();

        let mut output = vec![0; n];
        snap::raw::Decoder::new()
            .decompress(&compressed_input, &mut output)
            .unwrap();
    }
}
