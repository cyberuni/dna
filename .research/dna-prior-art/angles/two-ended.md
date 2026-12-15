# Deep pass: two-ended relations in separate stores, no coordinator (D4)

Date: 2026-12-14

## Question

Is there a production system that records a relation on both ends, each end in a separate store owned by a
different party, with no central coordinator, where either end alone is accepted? What happened in practice:
drift, spam, repair, abandonment?

## Short answer

No system found does exactly D4 and reports on it. Closest partial matches:

- **Wikipedia interlanguage links before Wikidata (2001-2013)**: the only real both-ends, separate-store, no-coordinator
  system at scale. Both ends were written by editors and bots. It was abandoned for a central hub, because the
  maintenance cost (quadratic edits, bot load, persistent errors) was too high. Best evidence for D4's cost.
- **Webmention / Pingback / Trackback**: the source holds the link, the target holds a record of it. Either
  end alone is accepted by the receiver after verification. Trackback (no verification) died of spam. Pingback and
  Webmention survive with verification, but with spam and stale-record problems.
- **ActivityPub/Mastodon**: `inReplyTo` on the reply, `replies` on the original, different servers. The original's side
  is knowingly incomplete by design, and the fix was to fetch from the reply side at read time.
- **Crossref / DataCite relations**: both sides may assert; Crossref itself creates the reverse. Either end alone is
  accepted. Reported: many links exist on one side only, and nobody counts the missing ones.
- **Bugzilla See Also**: two-way only inside one installation; across installations it stayed one-way.

Pattern across all of them: where both ends are really owned by different parties, the end that is
**asserted by the party with the interest** survives, and the other end is either (a) derived/fetched at read time, (b) filled by a
central index, or (c) missing for good. No system treats the missing end as fine without paying for it somewhere.

## Evidence

## Claim T1
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Meta-Wiki, "A newer look at the interlanguage link"
- URL: https://meta.wikimedia.org/wiki/A_newer_look_at_the_interlanguage_link
- Type: critique (design essay, fetched)
Notes:
- Pre-Wikidata, each language wiki stored its own links to every other wiki: both ends, separate stores (each wiki
  owned by its own community), no coordinator, a link on either end was accepted. The essay's costs: with 20
  languages "20*19=380 links to edit and maintain"; 100 languages "nearly 10,000"; 250 wikis up to 62,250 per
  topic. One rename causes "19 edits on other languages in case of 20 languages".
- Splits and disambiguations "take a human decision to correct" and "these kind of errors can be persistent".
- Proposed fix was a central hub; "finally implemented on Wikidata (2013)".
- Caveat: DNA's relation is pairwise (two ends), not an all-to-all mesh, so the quadratic cost does not apply. The
  persistence of errors after renames and splits does.

## Claim T2
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Addshore, "Review of the big Interwiki link migration" (Addbot operator)
- URL: https://addshore.com/2015/06/review-of-the-big-interwiki-link-migration/
- Type: builder write-up (fetched)
Notes:
- Separately maintained lists "had a habit of conflicting with one another due to the way that they were maintained".
- Addbot made "over 15 million edits" removing links through Phase 1; "hundreds of interwiki bots" became unnecessary.
  Example: Uzbek article page showed only 2 of 34 recent edits made by people; the rest were link bots.
  Bot edits fell to "below half" after the migration.
- Operator says the migration itself brought "not really any conflict... simply surprise"; outdated bots were blocked on
  some wikis.
- Shows a both-ends design only worked through a standing bot fleet. The "no coordinator" claim is weaker in
  practice: the bots acted as a de facto coordinator.

## Claim T3
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: Wikimedia Diff, "The great Wikipedia bot-pocalypse: Challenging an established narrative"
- URL: https://diff.wikimedia.org/2017/08/30/wikipedia-bot-pocalypse/
- Type: critique (fetched)
Notes:
- Reports Addbot reverting "146,614 contributions other bots had made to English Wikipedia" when stripping links
  Wikidata now supplied, across all 293 languages.
- Argues the famous "bot fights" (Tsvetkova et al. 2017, https://arxiv.org/abs/1609.04285; abstract fetched, full text
  not readable) were mostly routine link maintenance, not true conflict. Operator admits early on "some edit
  conflicts and small wars did actually happen" with outdated bots re-adding links.
- Secondary: a search summary of Geiger and Halfaker (CSCW 2017, https://dl.acm.org/doi/pdf/10.1145/3134684) says
  interwiki management and double-redirect fixes were 95.8% of bot-bot reverts. The PDF was unreadable, so this figure is
  unverified.
- Reading: there was heavy repair traffic, but disputed whether it was drift or housekeeping.

## Claim T4
Date: 2026-12-14
Status: mixed
Confidence: low
Source:
- Label: wikidata-l thread, "thoughts about a plan for enabling interlanguage linking"
- URL: https://lists.wikimedia.org/hyperkitty/list/wikidata@lists.wikimedia.org/thread/TJOPSTO4KF23MDC7G6MFJTH2LP3W6THL/
- Type: issue thread (fetched, partial)
Notes:
- During the move, pages with interwiki conflicts were to "work as they always did": Wikidata did not auto-resolve
  old local conflicts. Participants asked for this in the FAQ. Supports "tolerate an inconsistent end". No data on the
  number of one-way links; none found anywhere.

## Claim T5
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: IndieWeb wiki, Trackback
- URL: https://indieweb.org/Trackback
- Type: critique (fetched)
Notes:
- Trackback: a one-way request from the linker; "the linkee is not expected to do any verification that the linker
  actually has a link to the linkee"; "immediately overrun with spam", "largely abandoned due to being pretty much all
  spam". Accepting an end without checking the other end is the failure mode.
- Also cites fragile discovery (RDF inside HTML comments). No spam volume figures on the page.
- Caveat: Trackback's receiver stored a copy of the sender's claim; DNA's reader reads the claim from its store, so
  the sender is the owner's own end, not a stranger's. Spam risk depends on who can write an end in a store (D10 access).

## Claim T6
Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: IndieWeb wiki, webmention spam
- URL: https://indieweb.org/webmention_spam
- Type: critique (fetched)
Notes:
- Akismet: "almost 100% of Trackbacks and Pingbacks are spam". But in one month one site had "at least ~400x more
  comment-form spam than pingback spam".
- First native Webmention spam candidate was seen in 2018; still the only one as of July 2019. 2024: webmention.io
  rejected a spam profile that did not link the target, "the spammer is hoping webmention validation doesn't happen".
- Verification (fetch the source, check it links the target) kept spam low; a spammer can still publish a real
  link on a real spam page, so verification proves the link exists, not that it is wanted.
- Supports D4 with a rule: a receiver of an unowned end must verify against the other end before trusting. DNA's
  "either end alone is enough" has no such check in the spec.

## Claim T7
Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: W3C Webmention Recommendation
- URL: https://www.w3.org/TR/webmention/
- Type: spec (fetched)
Notes:
- Target stores a record of a mention whose evidence is the source page. Receiver "MUST perform an HTTP GET request on
  source" and require "an exact match of the target URL" before use. May re-verify later; on 410 or missing link
  "SHOULD delete the existing Webmention, or mark it as deleted". "Webmention does not maintain any state."
- So the two-ended record is explicitly a cache of the source: the source end is the home, the target end is derived and
  repairable. This answers the open question in conclusion.md (which end is the home): in Webmention, the end made by the
  party that links.
- Differs from D4: the target's record is not named from its own side ("mentioned by") and carries no independent claim.

## Claim T8
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: IndieWeb wiki, Webmention FAQ
- URL: https://indieweb.org/Webmention-faq
- Type: official docs / community wiki (fetched)
Notes:
- Webmention "by itself does not provide any new anti-spam measures"; spam is "its own issue" (Vouch extension proposed).
  Notes explicit support for updates and deletes versus Pingback. One implementation sends a mention on removal, and
  the receiver deletes its record when the source no longer links. Repair of stale ends exists but is per-implementation.
- Search summary (not fetched): one early adopter turned off his Webmention server in 2023 because of spam. Unverified.

## Claim T9
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Atwood 2006 on Trackback (cited by IndieWeb; claim relayed via search summary)
- URL: https://indieweb.org/Trackback (links to codinghorror.com post; not fetched)
Notes:
- Search summary says Atwood said in 2006 spam killed Trackback. The primary post was not fetched: unverified.

## Claim T10
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Mastodon discussion #22608, "Missing replies"
- URL: https://github.com/mastodon/mastodon/discussions/22608
- Type: issue thread (fetched)
Notes:
- Maintainer: "This is expected behavior, as Mastodon doesn't ensure it gets all replies to remote posts." Servers fetch
  the parent and self-replies. Doing more "would involve somehow subscribing to every post you may have seen" and
  "would massively increase the amount of traffic across the fediverse."
- The reply end (`inReplyTo`) lives with the author of the reply; the reverse end is lazy and incomplete. This is a
  "missing end by design" with a known cost: users see threads with holes. Matches D4's "not atomic", at the price of
  user-visible gaps. Only works because the child end is always reachable from the child.

## Claim T11
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Mastodon PR #10106, "Improved remote thread fetching"
- URL: https://github.com/mastodon/mastodon/pull/10106
- Type: issue thread (fetched)
Notes:
- Maintainer: "The `replies` collection is never going to be truly exhaustive anyway, we might exclude muted users,
  private posts, etc." Collection capped at 5 same-server replies; reviewer objected "only listing 5 of them seems
  inaccurate, without a way to indicate that there's more"; no way existed to mark a collection incomplete.
- Shows the reverse end cannot be complete when each server filters by its own access rules (cf. D10), and that no
  "this list is partial" marker existed.

## Claim T12
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Mastodon docs, "Using the network features" (fetch replies)
- URL: https://docs.joinmastodon.org/user/network/
- Type: official docs (fetched)
Notes:
- Since 4.4 an opt-in feature fetches missing replies when a post is expanded: "your server will attempt to fetch any
  replies that it does not already know about from other servers", with a cooldown, and misses followers-only posts,
  private mentions, and servers requiring authorization. Repair was done at read time from the owner end, not by
  writing the missing end. Closest production precedent for DNA's "read from source, keep no copy".
- Search summary names PR #32615 (and #34147, #34151) and `FETCH_REPLIES_ENABLED`; not fetched. Third-party tool
  FediFetcher also exists (summary only).

## Claim T13
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: W3C ActivityPub Recommendation
- URL: https://www.w3.org/TR/activitypub/
- Type: spec (fetched)
Notes:
- The fetched text defines no `replies` collection requirement; `likes` and `shares` are optional (MAY). `inReplyTo` is
  used for addressing and forwarding. Section 7.1.2 forwarding ("ghost replies") lets the original author's server
  forward a reply to its followers, under conditions, with a recursion limit.
- The spec therefore leaves the inverse end optional: either end alone is accepted, by design. Supports D4's shape
  and also why holes are expected. (Bridgy Fed issue #1739, https://github.com/snarfed/bridgy-fed/issues/1739, says
  via search summary that no major implementation fully implements reply collections; not fetched.)

## Claim T14
Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: Crossref docs, Relationships
- URL: https://www.crossref.org/documentation/schema-library/markup-guide-metadata-segments/relationships/
- Type: official docs (fetched)
Notes:
- Relation types come in reciprocal pairs (`isSupplementTo`/`isSupplementedBy`). "A bidirectional relation is automatically
  created by us when a relation is created in the deposit of one item in a pair." The depositing DOI is the
  "claimant". "The other item does not need to have its metadata directly contain the relationship."
- Either end alone is enough, and each end names the relation from its own side: very close to D4's wording. But the
  inverse is generated by a central registry (Crossref), the coordinator DNA lacks. Only DOI existence is checked
  at deposit; the page says nothing on conflicting claims.

## Claim T15
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Scholarly Kitchen, "What's Up with Data Citations?" (2018)
- URL: https://scholarlykitchen.sspnet.org/2018/05/28/whats-up-with-data-citations/
- Type: critique (fetched)
Notes:
- Dryad, which only hosts article-linked data, received 4538 packages in 2017, which "should have led to 4538 data
  citations being passed to Crossref". Crossref held "a lifetime total of 4752 data citations"; "another 4473 linkages
  ... didn't make it." Cause given: publisher incentive and process (the article was published before the dataset existed;
  authors confused). One end exists, the other never gets written.
- Comments claim ScholeXplorer offers "18 million bidirectional data-article links" (commenter claim, not verified).
- Drift cause is timing and ownership: the party who writes the second end often does not know of, or is not
  motivated to write, the first.

## Claim T16
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Van Wettere, Data Science Journal 2021, dataset affiliation in DataCite vs Scholexplorer
- URL: http://datascience.codata.org/articles/10.5334/dsj-2021-013/ (DOI 10.5334/dsj-2021-013)
- Type: paper (fetched)
Notes:
- 257 dataset DOIs from five Flemish universities. Scholexplorer found related literature for only 14; for 7 of
  those 14 the DataCite metadata lacked the publication link; Harvard Dataverse links Scholexplorer found were "not in
  DataCite" even though the Dataverse has a related-publication field. Depositors often do not record links.
- Overall missing links cannot be measured, because "their absence is nowhere registered". This is the direct
  warning for DNA: one-ended relations are invisible unless something looks from the other side.
- Caveat: small sample, one region.

## Claim T17
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: Mannocci et al., curated OpenAIRE graph (ACM 2023)
- URL: https://dl.acm.org/doi/full/10.1145/3597310
- Type: paper (from search summary only, not fetched)
Notes:
- Per summary: the direction of supplement relations was often wrong. The authors replaced all `IsSupplementTo` edges on
  Zenodo datasets with `IsSupplementedBy` after manual checks. Shows the named-from-each-side vocabulary gets
  misapplied in practice (direction errors). Unverified beyond the summary.

## Claim T18
Date: 2026-12-14
Status: mixed
Confidence: low
Source:
- Label: NFDI4Chem, Analysis of identifier relations in Crossref and DataCite
- URL: https://nfdi4chem.pages.rwth-aachen.de/pubstandards-doi-metadata/
- Type: critique (search summary only)
Notes:
- Per summary: little use of `is-supplemented-by` in Crossref outside crystallography; CCDC alone accounts for about 962k
  DataCite `IsSupplementTo` links; some records chose a relation type but entered placeholder text instead of an
  identifier. Unverified; suggests one registry's relation use is dominated by a few bulk depositors.

## Claim T19
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Red Hat Bugzilla 584944 (See Also: one-way vs two-way)
- URL: https://bugzilla.redhat.com/show_bug.cgi?id=584944
- Type: issue thread (fetched)
Notes:
- See Also "was originally meant to reference other bugs outside of the current Bugzilla installation, so there is not a two
  way relationship similar to blocks and depends on"; the referenced bug "does not know anything about the relationship".
  Decision: two-way for local bug IDs, one-way for external; "We will use See Also for local relationships and use
  External Bugs for external relationships." Reason for no remote write: the other side may not be a Bugzilla (or not
  migrated yet).
- Search summaries of Mozilla bugs 853479, 231429 (bz-seealso proposed two-way across installations) and Red Hat
  652666 (auto-creating remote bugs rejected, product and component mappings "not maintainable") were not fetched.
- A production system that tried two-way across parties, gave it up for lack of write access and mapping, and kept
  one end.

## Claim T20
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Atlassian REST docs, Jira remote issue links
- URL: https://developer.atlassian.com/cloud/jira/platform/rest/v2/api-group-issue-remote-links/
- Type: official docs (search result; not fetched). Supporting: curie-eng/curie#4358 (design doc, search summary)
Notes:
- A remote link is stored on the Jira issue only, keyed by a `globalId`; nothing is written to the remote system. To
  get a back-reference on GitHub, integrations rely on the Jira key in the PR text; an Atlassian maintainer called
  GitHub for Jira "one way ingestion" (summary, issue 1233, not fetched). Practice: each tool holds the end it can
  write, and the integration derives the other from text. Weak evidence; no incident data.

## Claim T21
Date: 2026-12-14
Status: mixed
Confidence: low
Source:
- Label: GitHub cross-reference reports (github-metadata-mirror #20/#21; codecheckers testing-dev-register #261)
- URL: https://github.com/0xB10C/github-metadata-mirror/issues/20
- Type: issue thread (search summary only; no official GitHub doc found)
Notes:
- "Mentioned in" is written on the target's timeline automatically from the source's text: GitHub is the
  coordinator here (one party). Visibility depends on viewer permission: events from private repositories are hidden
  or nulled for tokens that cannot read them; a mirror leaked non-public events using a personal token. Editing or
  deleting the mention did not remove the event in one user's report (unverified).
- Relevant to D10: the reverse end's visibility is per-viewer; it belongs to the access model, not to the data.

## Claim T22
Date: 2026-12-14
Status: contradicts
Confidence: medium
Source:
- Label: Zuul gating docs, Depends-On
- URL: https://zuul-ci.org/docs/zuul/latest/gating.html
- Type: official docs (fetched)
Notes:
- `Depends-On:` is declared on one change only ("Change A may depend on B, but B may not depend on A"), across repos
  and across Gerrit/GitHub. A one-ended relation by design, with the scheduler as the sole reader. Not a two-ended
  system; useful as the pure "one end, read by a central tool" contrast. Not searched for incidents.

## Gaps

- No source gives a count of one-way (asymmetric) interlanguage links before Wikidata, or of missing reverse
  Pingback/Webmention records. No incident report from a system that deliberately tolerates a missing end beyond
  Mastodon's and Crossref's stated behaviour.
- Geiger and Halfaker's figures, the Atwood post, Mannocci (T17), NFDI4Chem (T18) and the Jira/GitHub items rest on
  search summaries only.
- Not searched in depth: Jira-GitHub integration incident threads, Gerrit cross-repo, DataCite blog 10.5438/h16y-3d72
  (named in the Scholarly Kitchen comments, not fetched), Scholix FAQ.

## Takeaways for D4

1. Both ends in separate stores with no coordinator existed at scale only once (Wikipedia interlanguage links) and was
   replaced by a hub after about twelve years, because upkeep needed hundreds of bots and errors persisted after
   renames and splits (T1, T2).
2. Where either end alone is accepted today (Webmention, ActivityPub, Crossref, Bugzilla), one end is the home and the
   other is derived: re-verified from the source (T7), fetched at read time (T12), or generated by a registry (T14).
   DNA's spec does not say which end is the home; these systems all do.
3. A missing end is invisible unless a reader looks from the other side (T16). Mastodon's stated reason for not
   chasing it is traffic cost (T10).
4. An accepted end needs a trust rule when a stranger can write it: verification kept Webmention spam low, its absence killed
   Trackback (T5, T6). In DNA this maps to write access in the store (D10).
5. Reverse ends are filtered by the holder's access rules, so completeness cannot be promised (T11, T12, T21).
