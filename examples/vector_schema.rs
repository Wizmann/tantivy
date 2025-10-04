/// # Vector Schema Example
///
/// This example shows how to create a schema with a vector field,
/// add documents with vector data.
///

use tantivy::schema::*;
use tantivy::*;
use tempfile::TempDir;

fn main() -> tantivy::Result<()> {
    // Create a temporary directory for the index
    let index_path = TempDir::new()?;

    // Build the schema
    let mut schema_builder = Schema::builder();
    let product_id = schema_builder.add_u64_field("product_id", FAST | STORED);
    let price = schema_builder.add_f64_field("price", STORED);
    let embedding = schema_builder.add_f64_field("embedding", FAST | STORED | VECTOR);
    let schema = schema_builder.build();

    let field_entry = schema.get_field_entry(embedding);
    let field_type = field_entry.field_type();
    println!("Embedding field: vector={}, fast={}, stored={}",
        field_type.is_vector(),
        field_type.is_fast(),
        field_entry.is_stored()
    );

    Ok(())
}