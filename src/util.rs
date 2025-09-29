pub fn diagnose_page(page: &pdf::object::PageRc, resolver: &impl pdf::object::Resolve) {
    println!("\nPAGE DIAGNOSTICS\n");
    
    // Check contents
    match &page.contents {
        Some(contents) => {
            println!("✓ Has contents");
            println!("  Parts: {:?}", contents.parts);
            match contents.operations(resolver) {
                Ok(ops) => println!("  Operations: {}", ops.len()),
                Err(e) => println!("  ✗ Failed to get operations: {:?}", e),
            }
        }
        None => println!("✗ No contents"),
    }
    
    // Check resources
    match &page.resources {
        Some(_) => println!("✓ Has resources"),
        None => println!("✗ No resources"),
    }
    
    // Check annotations
    // match &page.annot {
    //     Some(annots) => println!("✓ Has {} annotations", annots.len()),
    //     None => println!("✗ No annotations"),
    // }
    
    // Check other fields
    println!("Media box: {:?}", page.media_box);
    println!("Crop box: {:?}", page.crop_box);
    println!("\n");
}
