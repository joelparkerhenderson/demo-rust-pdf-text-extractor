//! Demo Rust PDF Parser
//! 
//! Syntax:
//! 
//! ```sh
//! demo-rust-pdf --input-file example.pdf
//! ```
//! 
//! Credit to the original implementation here:
//! 
//! <https://adventures.michaelfbryan.com/posts/parsing-pdfs-in-rust/>
//! 
//! There is a Rust crate called "pdf" for parsing PDF documents.
//! 
//! The struct pdf::file::File represents the overall document.
//! 
//! The struct pdf::file::File is a fancy list of pdf::object::Page pages.
//! 
//! The struct pdf::object::Page content is a list of pdf::content::Op operations.
//! 
//! PDF is less like declarative format containing a bunch of high-level objects
//! like Table and Heading and so on (almost like HTML), and more like an
//! interpreted programming language where you’ll go through each Operation in a
//! page executing draw calls and updating the renderer’s state as you go.
//! 
//! Op-code descriptions:
//! 
//! - BT = Begin Text
//! - ET = End Text
//! - g = Set Grey Level
//! - l = Line To
//! - m = Move To
//! - Q = Restore graphics state
//! - q = Save graphics state
//! - re = Append rectangle to path
//! - S = Stroke
//! - Td = Move text position
//! - Tj = Show text
//
//! To identify the rows and the cells in a document we need to find each of the
//! text objects (everything between BT and ET operations) and do probably
//! something funky with their coordinates.

mod args;
mod util;
mod my_parser;
mod text_chunk;

use args::Args;
use clap::Parser;
use crate::my_parser::MyParser;
use pdf::object::Resolve;

fn main() -> Result<(), pdf::PdfError> {
    let args = Args::parse();
    let file = pdf::file::FileOptions::cached().open(&args.input_file).unwrap();
    let resolver = file.resolver();
    file.pages()
    .filter_map(|page_result: Result<pdf::object::PageRc, pdf::PdfError>| page_result.ok())
    .for_each(|page| {
        // crate::util::diagnose_page(&page, &resolver);

        // A PDF file might store its information in different ways.
        // One way is in "contents" and another way is in "resources".
        if let Some(ref contents) = page.contents {
            if let Ok(ops) = contents.operations(&resolver) {
                println!("  Operations: {}", ops.len());
                let parser = MyParser { ops: ops.iter() };
                parser.for_each(|text_chunk| {
                    println!("{}", text_chunk.text);
                });
            }
        }

        // Process XObjects (where text might actually be)
        if let Some(ref maybe_ref_resources) = page.resources {
            let xobjects = match maybe_ref_resources {
                pdf::object::MaybeRef::Direct(shared) => &shared.xobjects,
                pdf::object::MaybeRef::Indirect(rc_ref) => &rc_ref.xobjects,
            };
            println!("{:?}", xobjects);
            // Process each XObject
            for (name, ref_xobject) in xobjects.iter() {
                println!("XObject: {}", name);
                let plain_ref= ref_xobject.get_inner();
                if let Ok(xobject) = resolver.resolve(plain_ref) {
                    // XObjects can contain content streams with text
                    // println!("XObject: {:?}", xobject);
                }
            }
        }           
    });
    Ok(())
}

    