//! Minimal JSON helpers (no external crates) for story objects.
use crate::nucleo::Story;
fn field_str(obj:&str,key:&str)->Option<String>{
    let pat=format!("\"{}\"",key); let i=obj.find(&pat)?+pat.len();
    let rest=obj[i..].trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
    let mut out=String::new(); let mut chars=rest.chars();
    while let Some(c)=chars.next(){ match c { '"' => return Some(out),
        '\\' => { match chars.next(){ Some('n')=>out.push('\n'), Some('t')=>out.push('\t'),
            Some(other)=>out.push(other), None=>return None } }
        _=>out.push(c) } }
    None
}
fn field_num(obj:&str,key:&str)->Option<f64>{
    let pat=format!("\"{}\"",key); let i=obj.find(&pat)?+pat.len();
    let rest=obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end=0; for (j,c) in rest.char_indices(){
        if c.is_ascii_digit()||c=='.'||c=='-' { end=j+c.len_utf8(); } else { break; } }
    rest[..end].parse().ok()
}
pub fn budget_of(input:&str)->i64{ field_num(input,"budget_minutes").map(|v| v as i64).unwrap_or(120) }
/// Parse {"budget_minutes":N,"stories":[{...}]} (also accepts a bare array).
pub fn parse_stories(input:&str)->Result<Vec<Story>,String>{
    let mut out=Vec::new(); let mut depth=0i32; let mut start:Option<usize>=None;
    let mut in_str=false; let mut prev=' ';
    for (i,c) in input.char_indices(){
        if c=='"' && prev!='\\' { in_str=!in_str; }
        if !in_str { match c {
            '{'=>{ if depth==1 { start=Some(i); } depth+=1; }
            '}'=>{ depth-=1; if depth==1 { if let Some(s)=start.take(){
                let obj=&input[s..=i];
                if let Some(id)=field_str(obj,"id"){
                    out.push(Story{ id,
                        title:field_str(obj,"title").unwrap_or_default(),
                        community:field_str(obj,"community").unwrap_or_default(),
                        theme:field_str(obj,"theme").unwrap_or_default(),
                        minutes:field_num(obj,"minutes").ok_or("missing minutes")? as i64,
                        consent:field_str(obj,"consent").unwrap_or_else(||"unknown".into()),
                        credit:field_str(obj,"credit").unwrap_or_default() });
                } } } }
            _=>{} } }
        prev=c;
    }
    if out.is_empty(){ return Err("no stories found".into()); }
    Ok(out)
}
