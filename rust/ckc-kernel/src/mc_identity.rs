use crate::k5_bytes::{append, nat_bytes};
#[cfg(verus_keep_ghost)]
use ckc_spec::model::{bytes_seq, facts_block, file_records, id_record, identity_frame};
use vstd::prelude::*;

verus! {

// mc D4 (amendment spike): the identity frame over the bytes the checked program is built from;
// the shell hashes each record's input + this frame (SHA-256 = a pinned trusted dependency).
fn record(out: &mut Vec<u8>, tag: &[u8], len: usize, digest: &Vec<u8>)
    ensures
        final(out)@ == old(out)@ + id_record(tag@, len as nat, digest@),
{
    append(out, tag);
    out.push(0u8);
    let n = nat_bytes(len as u64);
    append(out, n.as_slice());
    out.push(0u8);
    append(out, digest.as_slice());
    out.push(10u8);
    proof {
        assert(out@ =~= old(out)@ + id_record(tag@, len as nat, digest@));
    }
}

// B: each direct fact's text + LF.
pub fn facts_text(facts: &Vec<Vec<u8>>) -> (out: Vec<u8>)
    ensures
        out@ == facts_block(bytes_seq(facts@)),
{
    let ghost s = bytes_seq(facts@);
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0usize;
    while i < facts.len()
        invariant
            s == bytes_seq(facts@),
            i <= facts@.len(),
            out@ == facts_block(s.take(i as int)),
        decreases facts.len() - i,
    {
        append(&mut out, facts[i].as_slice());
        out.push(10u8);
        proof {
            assert(s.take(i + 1).drop_last() =~= s.take(i as int));
            assert(s.take(i + 1).last() == facts@[i as int]@);
            assert(out@ =~= facts_block(s.take(i + 1)));
        }
        i += 1;
    }
    proof {
        assert(s.take(facts@.len() as int) =~= s);
    }
    out
}

pub fn frame(
    schema: &Vec<u8>,
    schema_digest: &Vec<u8>,
    docs: &Vec<Vec<u8>>,
    digests: &Vec<Vec<u8>>,
    facts: &Vec<Vec<u8>>,
    facts_digest: &Vec<u8>,
) -> (r: Option<Vec<u8>>)
    ensures
        r is None <==> digests@.len() != docs@.len(),
        r matches Some(f) ==> f@ == identity_frame(
            schema@,
            schema_digest@,
            bytes_seq(docs@),
            bytes_seq(digests@),
            bytes_seq(facts@),
            facts_digest@,
        ),
{
    if digests.len() != docs.len() {
        return None;
    }
    let t_schema: &[u8] = b"schema";
    let t_file: &[u8] = b"file";
    let t_facts: &[u8] = b"facts";
    proof {
        reveal_byteslit(b"schema");
        reveal_strlit("schema");
        reveal_byteslit(b"file");
        reveal_strlit("file");
        reveal_byteslit(b"facts");
        reveal_strlit("facts");
        reveal(ckc_spec::v1text::ascii);
        assert(t_schema@ == ckc_spec::v1text::ascii("schema"@));
        assert(t_file@ == ckc_spec::v1text::ascii("file"@));
        assert(t_facts@ == ckc_spec::v1text::ascii("facts"@));
    }
    let ghost ds = bytes_seq(docs@);
    let ghost gs = bytes_seq(digests@);
    let mut out: Vec<u8> = Vec::new();
    record(&mut out, t_schema, schema.len(), schema_digest);
    let ghost head = out@;
    let mut i = 0usize;
    while i < docs.len()
        invariant
            ds == bytes_seq(docs@),
            gs == bytes_seq(digests@),
            digests@.len() == docs@.len(),
            t_file@ == ckc_spec::v1text::ascii("file"@),
            i <= docs@.len(),
            out@ == head + file_records(ds.take(i as int), gs),
        decreases docs.len() - i,
    {
        record(&mut out, t_file, docs[i].len(), &digests[i]);
        proof {
            assert(ds.take(i + 1).drop_last() =~= ds.take(i as int));
            assert(ds.take(i + 1).last() == docs@[i as int]@);
            assert(gs[i as int] == digests@[i as int]@);
            assert(out@ =~= head + file_records(ds.take(i + 1), gs));
        }
        i += 1;
    }
    proof {
        assert(ds.take(docs@.len() as int) =~= ds);
    }
    let ghost body = out@;
    if facts.len() > 0 {
        let b = facts_text(facts);
        record(&mut out, t_facts, b.len(), facts_digest);
    }
    proof {
        if facts@.len() == 0 {
            assert(out@ =~= body + Seq::<u8>::empty());
        }
    }
    Some(out)
}

} // verus!
