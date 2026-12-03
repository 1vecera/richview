# Hosted deletion API

The hosted Account client can offer two separate actions. A browser session and its CSRF token are required for every change. The caller is the person in that session; a request cannot select another person.

Before either action, the person verifies their identity. A password holder posts their password to `/api/account/deletion/verify`. A social account starts `POST /api/account/deletion/verify/{provider}` and opens the returned URL in the same browser. The provider is asked for a fresh login. If its answer does not include an authentication time, RichView sends a one-hour confirmation link to the account's verified address. The link must be confirmed in the browser that started the request. Verification lasts ten minutes and can be used for either action.

With manual mail, the outbox holds a request without a live link. Dispatch issues the one-hour link only while the original session is still active.

For account deletion, `GET /api/account/deletion` returns a plan and a `scope` value. The plan describes each organization, the reports affected and any successor needed. Show it before sending `POST /api/account/deletion` with `{"scope":"…","confirm":true,"successors":{"organization-id":"member-id"}}`. Omit `successors` when none are needed. A changed scope is refused and needs a new preflight. The server removes sole-member organizations and their reports. Shared organization reports stay and pass to another owner; email daniel@richview.ai about personal content in shared reports.

A successful account request returns `202`, a `statusId`, and a status-only token once. The account and its credentials are revoked when the job is recorded; the server continues the job after a restart or partial failure. `GET /api/account/deletion/status/{statusId}` accepts the token as a bearer credential and reports pending stores for that job. The token grants no account or report access and expires when the job finishes or after 24 hours. Save it only for the period needed to check progress. A missing or expired token does not mean that deletion succeeded.

For data deletion, `GET /api/account/data-deletion` returns the plan, scope and any reports still pending. Confirm with `POST /api/account/data-deletion` and `{"scope":"…","confirm":true}`. It removes the listed reports controlled by the person in sole-member organizations, including all versions and stored attachments, while retaining the account. Shared organization reports are excluded. The server records the confirmed list before removing anything and resumes pending work after a restart. A `202` response means work remains; check the preflight for pending reports.

Neither action removes downloads, other devices' drafts, public caches, external assets or backups. They do not cover the separate update list or Publish stores. Account deletion asks the current browser to clear its stored drafts; other devices need their own cleanup. A report address can leave a deletion marker. Provider and recipient mail copies, security records and operational logs have their own boundaries.

## The Account pages

The Account page ends with two links, Delete my data and Delete my account, to `/account/delete-data` and `/account/delete-account`. Each page shows the preflight in words (what is deleted, what stays and why), then the verification step, then the confirmation: the exact words typed, and a named successor for each shared organization the person owns with no other owner. The forms post to `/ui/account/…`, work without script, pass the same session, CSRF and origin check as the JSON routes and call the same handlers. A change of scope, a wrong word or an expired verification deletes nothing and shows the plan again.

Closing an account signs the person out and shows the status key once, in the body of that answer: the page is `no-store` and the key is never in an address, a redirect or a log. `/account/deletion-status` takes a key from a form body and lists what is still being removed. A key without a record is reported as "No record", which does not prove that everything is gone.
