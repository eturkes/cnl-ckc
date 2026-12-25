// The reviewer site's entries of `crate::fuzz` (contract fz).
use super::{intake, request, serve};
use crate::v1_cli::review_src;
use ckc_kernel::{EBundle, EPostDocument, EPostGuideline, EPostOutcome, EPostState, ERequest};
use ckc_kernel::{ESrc, contract};

const PORT: u16 = 8765;
const SESSION: &[u8] = b"5e55100000000000000000000000000000000000000000000000000000000000";

pub(crate) fn read(b: &[u8]) -> Option<ERequest> {
    let mut config = request::Config::new(PORT);
    config.session = SESSION.to_vec();
    match serve::parse(b, &config) {
        Ok(serve::Parsed::Request(request)) => Some(request),
        _ => None,
    }
}
// A decision form's body behind the gate, on the one document of a guideline without a ledger: a
// prepared ledger must read back as valid.
pub(crate) fn form(b: &[u8]) -> bool {
    let (request, state) = posted(b);
    let EPostOutcome::Prepared { candidate, .. } = contract::ui_post_outcome(&request, &state)
    else {
        return false;
    };
    let (rows, issue) = contract::check_ledger(&review_src(candidate), &vec![b"d".to_vec()]);
    assert!(rows.len() == 1 && issue.is_none(), "prepared ledger");
    true
}
pub(super) fn posted(b: &[u8]) -> (ERequest, EPostState) {
    let commit = vec![b'c'; 40];
    let review = vec![b'd'; 64];
    let request = ERequest {
        method: b"POST".to_vec(),
        path: b"/g/a/doc/d.html".to_vec(),
        host: format!("127.0.0.1:{PORT}").into_bytes(),
        origin: None,
        content_type: b"application/x-www-form-urlencoded".to_vec(),
        cookie: Some([b"ckc-session-8765=", SESSION].concat()),
        body: Some(b.to_vec()),
    };
    let at = contract::ui_posted_commit(b).filter(|c| *c == commit);
    let bundle = EBundle {
        docid: b"d".to_vec(),
        ace: review.clone(),
        cov: review.clone(),
        pay: review.clone(),
        voc: review.clone(),
        review: review.clone(),
    };
    let document = EPostDocument {
        docid: b"d".to_vec(),
        render_error: None,
        at_commit: at.map(|c| (c, review)),
        decided: b"absent".to_vec(),
    };
    let state = EPostState {
        port: PORT,
        token: b"token".to_vec(),
        session: SESSION.to_vec(),
        models: Ok(vec![EPostGuideline {
            gid: b"a".to_vec(),
            documents: vec![document],
            fresh: Ok(vec![bundle]),
            ledger: ESrc::Missing,
            ledger_digest: b"absent".to_vec(),
        }]),
        now: b"2026-01-02T03:04:05Z".to_vec(),
        commit,
    };
    (request, state)
}
pub(crate) fn coverage(b: &[u8]) -> bool {
    intake::coverage(b, "a").is_ok()
}
pub(crate) fn manifest(b: &[u8]) -> bool {
    intake::manifest(b, "a", &["d".into()]).is_ok()
}
