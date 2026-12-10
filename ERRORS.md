# Error messages

Each error message in Redlib links to its entry here. An entry says what the message means and what may fix it. Posts, searches and wiki pages inside a subreddit show the subreddit's message.

Most fixes are for the person who hosts the instance and need a Reddit session: see [Reddit session](CONFIGURATION.md#reddit-session). As a visitor you can try [another instance](https://github.com/redlib-org/redlib-instances/blob/main/instances.md).

## NSFW

> r/x is NSFW and only available with a Reddit session

Reddit shows NSFW subreddits only to accounts marked as over 18. This instance asked without such an account.

Host: try setting or renewing `REDLIB_REDDIT_COOKIE`. Redlib marks the session's account as over 18 by itself unless `REDLIB_REDDIT_COOKIE_SET_OVER_18` is `off`.

## Age-restricted

> r/x is age-restricted and only available with a Reddit session

The subreddit is not NSFW, but Reddit still limits it to adult accounts (for example r/trees) and hides its posts from logged-out visitors.

Host: try setting or renewing `REDLIB_REDDIT_COOKIE`, and leave `REDLIB_REDDIT_COOKIE_SET_OVER_18` on.

## Gated

> r/x is gated and only available with a Reddit session

Reddit puts a warning in front of this subreddit (for example drug-related ones) that an account has to accept once.

Host: try setting or renewing `REDLIB_REDDIT_COOKIE`. Redlib accepts the warning for the session's account by itself unless `REDLIB_REDDIT_COOKIE_OPT_IN_GATED` is `off`.

## Session required

> r/x is only available with a Reddit session

Reddit hides this subreddit from logged-out visitors. It is NSFW, age-restricted or gated; Reddit did not tell this instance which.

Host: try setting or renewing `REDLIB_REDDIT_COOKIE`, and keep `REDLIB_REDDIT_COOKIE_SET_OVER_18` and `REDLIB_REDDIT_COOKIE_OPT_IN_GATED` on.

## Quarantined

> r/x is quarantined and only available with a Reddit session

Reddit quarantined this subreddit because of its content and only shows it to accounts that opted in to it.

Host: try setting or renewing `REDLIB_REDDIT_COOKIE`. Redlib opts the session's account in by itself unless `REDLIB_REDDIT_COOKIE_OPT_IN_QUARANTINED` is `off`.

## Private

> r/x is a private community

Only members approved by the subreddit's moderators can see it. No instance can open it, unless its session's account is a member.

Host: set `REDLIB_REDDIT_COOKIE` to the session of an account the moderators approved. Redlib takes turns between its sessions, so every session's account needs to be a member.

## Premium only

> r/x is only available to Reddit Premium members

Reddit shows this subreddit (for example r/lounge) only to accounts with Reddit Premium. A session helps only if its account has Premium.

Host: set `REDLIB_REDDIT_COOKIE` to the session of an account with Reddit Premium. Redlib takes turns between its sessions, so every session's account needs Premium.

## Banned

> r/x has been banned from Reddit

Reddit removed this subreddit for breaking its rules. No instance can open it.

Host: nothing to fix. No account can open a banned subreddit.

## Not found

> r/x does not exist

Reddit knows no subreddit with this name. Check the spelling.

Host: nothing to fix.

## User suspended

> u/x has been suspended

Reddit suspended this account for breaking its rules and hides its profile, posts and comments. No instance can open it.

Host: nothing to fix. No account can open a suspended profile.

## User not found

> u/x does not exist

Reddit knows no account with this name. Check the spelling. Reddit gives the same answer for an account that was deleted.

Host: nothing to fix.

## Request refused

> Reddit refused this request

Reddit answered 403 Forbidden instead of the content. It refuses more and more requests that come without a logged-in account, and sometimes all requests from an instance's address.

Host: try setting or renewing `REDLIB_REDDIT_COOKIE`. If a session is set, it may have expired or run out of requests for now.

Visitor: try again later.

## NSFW posts missing

> NSFW posts are missing because this instance has no Reddit session

You have "Show NSFW posts" on, but Reddit leaves NSFW posts out of search results, user pages and some combined feeds unless an account marked as over 18 asks. The page shows everything else.

Host: set `REDLIB_REDDIT_COOKIE`. Redlib marks the session's account as over 18 by itself unless `REDLIB_REDDIT_COOKIE_SET_OVER_18` is `off`.

## NSFW session failed

> NSFW posts are missing because this instance's Reddit session failed

You have "Show NSFW posts" on and this instance has a Reddit session, but Reddit didn't answer it this time, so the page was loaded without an account and has no NSFW posts.

Host: check the log for the session's error. The session may have expired or run out of requests for now.

Visitor: try again later.

## Combined feed refused

> Reddit refused this combined feed

Feeds that combine several subreddits, like a front page of subscriptions or r/a+b, come from an API that Reddit refuses to this instance. The subreddits listed under the message still open one by one.

Host: try setting or renewing `REDLIB_REDDIT_COOKIE`.

## Combined feed empty

> r/a+b has no subreddit that Reddit shows in a combined feed

Every subreddit of this feed is one Reddit leaves out of combined feeds: quarantined, banned, private, Premium-only or missing. Quarantined ones are left out for accounts that opted in too. The subreddits listed under the message open one by one, or say why they don't.

Host: nothing to fix.
