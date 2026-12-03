---
title: Server, access and API
description: Identities, immutable versions, permissions and the native server's API.
styles: [scientific]
---

A RichView server gives every published version a permanent address and decides who can open it. This page is the reference for those addresses, the permissions and the API. To publish for the first time, start with the [publishing walkthrough](https://richview.ai/docs/publishing); to set up a server for your team, for example on a virtual machine in Azure, follow [run your own server](https://richview.ai/docs/self-hosting).

RichView Cowork is the report server: RichView runs it at `https://app.richview.ai` and serves reports from `https://reports.richview.ai`. Create an account there for an individual, revocable author token, or run your own server.

## Version and source behavior

| Path | Native server behavior |
| --- | --- |
| `/r/first-report` | Highest release version, unless pinned by its owner. |
| `/r/first-report/v/0.0.1` | Immutable rendered version. |
| `/raw/first-report/v/0.0.1` | Retained Rich Markdown source. |
| `/api/reports/first-report/versions` | Stored version list. |
| `/api/reports/first-report/v/0.0.1` | Retained source, resources and styling bundle. |

`POST /api/reports` creates an unused address by default. A client that intends to revise an existing report can send `"new": false` to require that address. An unused slug then returns HTTP 409 with `publish.new-slug` and stores nothing. Creation requires permission to publish, and every revision requires edit access to the report.

Publishing the same slug/version again returns `created: false` and preserves the first content. Increase the version to create a revision. The address `/r/<slug>` serves the highest release version, ranked by SemVer (a prerelease ranks below its release), unless the owner pins one; publishing a lower version does not move it. Changed content under a published version is refused as `publish.version-exists`, nothing is ever pruned, a deleted version answers 410 and can never be published again, and a server quota refuses a publication as `publish.quota`. The server retains source/resources for authenticated regeneration.

## Who can read a report

A new report is private to its owner and the people the owner names; the owner or an admin can share it with the whole organisation or with anyone who has the link (`richview server --default-visibility` changes the starting point for the server). People sign in with an email and a password, or a script uses a person's token. Admins add people and roles on the `/governance` page and see the audit trail there. A report you may not see answers exactly like one that does not exist.

Sign-in accepts email addresses up to 254 bytes and passwords up to 4,096 bytes. Someone whose existing password is longer chooses a new one: through the reset mail on the hosted service, or through a sign-in link from an administrator on your own server.

Report pages are served from an origin of their own, apart from sign-in and the API: `richview server` listens on a second port (`--report-port`, one above `--port` by default) and takes its public name from `--report-origin`; `--public-url` and `--report-origin` go together. Give the report origin a different host name from the app's, not only another port, because browsers share cookies between the ports of one host (the loopback example uses `127.0.0.1` for the app and `localhost` for the reports). The app's sign-in cookie is never sent on to report pages. Opening a report from the app hands a signed-in person over to the report origin with a one-minute, single-use ticket for that one report. "Anyone with the link" reports are not listed to anonymous callers.

`POST /api/validate` and `POST /api/check` run the `validate` and `check` operations on a report sent as text with its folder inventory, answer the same JSON as `--format json`, and store nothing. They need the right to publish.

A server for a team needs a machine of your own with HTTPS names and storage you back up. No `richview` command creates that machine for you.

## Run a server for your team

The [Cowork setup guide](https://richview.ai/docs/self-hosting) covers the container, persistent storage, separate HTTPS names and organization sign-in. To run the binary behind a local TLS proxy, set the two public origins and your storage directory.

```sh
richview server --bind 127.0.0.1 --port 4832 --report-port 4833 \
  --public-url https://richview.example.org \
  --report-origin https://reports.example.org \
  --quota-bytes 1073741824 --data-dir ./team-reports
```

Open the one-time setup link printed in the server console to create the first administrator. Sign in and open **People and roles** to add colleagues and review the audit trail. The example quota is one GiB. Back up the whole data directory and choose a quota that fits your retained reports. For a disposable local publishing exercise, follow the [loopback walkthrough](https://richview.ai/docs/publishing).
