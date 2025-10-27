use pest::Parser;
 
#[derive(pest_derive::Parser)]
#[grammar = "./grammar.pest"]
pub struct Grammar;
 
fn main() -> anyhow::Result<()> {
    let a = Grammar::parse(Rule::file, "12.5,-7,0.003\n")?;
    println!("{:?}", a);
 
    Ok(())
}
 