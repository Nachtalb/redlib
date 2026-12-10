//! The problems Redlib names in an error message, each with its entry in ERRORS.md.

use crate::utils::get_source_url;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
	Nsfw,
	AgeRestricted,
	Gated,
	/// One of the three above, when Reddit doesn't say which.
	SessionRequired,
	Quarantined,
	Private,
	PremiumOnly,
	Banned,
	NotFound,
	UserSuspended,
	UserNotFound,
	Refused,
	RefusedFeed,
	EmptyFeed,
	/// A notice on a page that loaded, not an error page.
	NsfwMissing,
	/// The same kind of notice.
	NsfwSessionFailed,
}

impl Problem {
	pub const ALL: [Self; 16] = [
		Self::Nsfw,
		Self::AgeRestricted,
		Self::Gated,
		Self::SessionRequired,
		Self::Quarantined,
		Self::Private,
		Self::PremiumOnly,
		Self::Banned,
		Self::NotFound,
		Self::UserSuspended,
		Self::UserNotFound,
		Self::Refused,
		Self::RefusedFeed,
		Self::EmptyFeed,
		Self::NsfwMissing,
		Self::NsfwSessionFailed,
	];

	/// The code backends report it with, its ERRORS.md anchor and its message.
	const fn entry(self) -> (&'static str, &'static str, &'static str) {
		match self {
			Self::Nsfw => ("nsfw", "nsfw", "{sub} is NSFW and only available with a Reddit session"),
			Self::AgeRestricted => ("age_restricted", "age-restricted", "{sub} is age-restricted and only available with a Reddit session"),
			Self::Gated => ("gated", "gated", "{sub} is gated and only available with a Reddit session"),
			Self::SessionRequired => ("session_required", "session-required", "{sub} is only available with a Reddit session"),
			Self::Quarantined => ("quarantined", "quarantined", "{sub} is quarantined and only available with a Reddit session"),
			Self::Private => ("private", "private", "{sub} is a private community"),
			Self::PremiumOnly => ("gold_only", "premium-only", "{sub} is only available to Reddit Premium members"),
			Self::Banned => ("banned", "banned", "{sub} has been banned from Reddit"),
			Self::NotFound => ("not_found", "not-found", "{sub} does not exist"),
			Self::UserSuspended => ("suspended", "user-suspended", "{user} has been suspended"),
			Self::UserNotFound => ("user_not_found", "user-not-found", "{user} does not exist"),
			Self::Refused => ("Reddit refused this request", "request-refused", "Reddit refused this request"),
			Self::RefusedFeed => ("refused_feed", "combined-feed-refused", "Reddit refused this combined feed"),
			Self::EmptyFeed => ("empty_feed", "combined-feed-empty", "{sub} has no subreddit that Reddit shows in a combined feed"),
			Self::NsfwMissing => ("nsfw_missing", "nsfw-posts-missing", "NSFW posts are missing because this instance has no Reddit session"),
			Self::NsfwSessionFailed => (
				"nsfw_session_failed",
				"nsfw-session-failed",
				"NSFW posts are missing because this instance's Reddit session failed",
			),
		}
	}

	pub const fn code(self) -> &'static str {
		self.entry().0
	}

	pub const fn anchor(self) -> &'static str {
		self.entry().1
	}

	/// The problem a backend's error `text` (without its ` | path`) names.
	pub fn of(text: &str) -> Option<Self> {
		// A 403 with no reason is all Reddit says about a post it won't show this account
		let refused = text.starts_with("Reddit error 403 \"null\"").then_some(Self::Refused);
		Self::ALL.into_iter().find(|problem| problem.code() == text).or(refused)
	}

	/// `name` is the subreddit or, for the user problems, the user.
	pub fn message(self, name: Option<&str>) -> String {
		let sub = name.map_or("This subreddit".to_string(), |sub| format!("r/{sub}"));
		let user = name.map_or("This user".to_string(), |user| format!("u/{user}"));
		self.entry().2.replace("{sub}", &sub).replace("{user}", &user)
	}

	pub fn help_url(self) -> String {
		format!("{}/blob/main/ERRORS.md#{}", get_source_url().trim_end_matches('/'), self.anchor())
	}

	/// The problem behind a feed's error `msg`. Feeds give no reason for a
	/// hidden subreddit; its `about.json` does.
	pub fn of_feed(msg: &str, nsfw: bool, about_error: Option<&str>) -> Option<Self> {
		match Self::of(msg.split(" | ").next().unwrap_or_default()) {
			Some(Self::SessionRequired) => Some(Self::hidden(nsfw, about_error)),
			found @ (None | Some(Self::Refused)) => about_error.and_then(Self::of).or(found),
			found => found,
		}
	}

	/// The problem behind a user listing's error `msg`. Listings give no reason
	/// for a missing or suspended user; the user's `about.json` does.
	pub fn of_user(msg: &str, about_error: Option<&str>) -> Option<Self> {
		let of = |text: &str| Self::of(text.split(" | ").next().unwrap_or_default());
		about_error.and_then(of).filter(|found| *found != Self::Refused).or_else(|| of(msg))
	}

	/// Why Reddit sent no feed for a subreddit (feeds give no reason), from what
	/// its `about.json` said: whether it is NSFW, or the error it failed with.
	pub fn hidden(nsfw: bool, about_error: Option<&str>) -> Self {
		match about_error {
			Some(error) => Self::of(error).unwrap_or(Self::SessionRequired),
			None if nsfw => Self::Nsfw,
			None => Self::AgeRestricted,
		}
	}
}

#[cfg(test)]
mod tests {
	use super::Problem;

	#[test]
	fn test_messages() {
		let message = |problem: Problem| problem.message(Some("x"));
		assert_eq!(message(Problem::Nsfw), "r/x is NSFW and only available with a Reddit session");
		assert_eq!(message(Problem::AgeRestricted), "r/x is age-restricted and only available with a Reddit session");
		assert_eq!(message(Problem::Gated), "r/x is gated and only available with a Reddit session");
		assert_eq!(message(Problem::SessionRequired), "r/x is only available with a Reddit session");
		assert_eq!(message(Problem::Quarantined), "r/x is quarantined and only available with a Reddit session");
		assert_eq!(message(Problem::Private), "r/x is a private community");
		assert_eq!(message(Problem::PremiumOnly), "r/x is only available to Reddit Premium members");
		assert_eq!(message(Problem::Banned), "r/x has been banned from Reddit");
		assert_eq!(message(Problem::NotFound), "r/x does not exist");
		assert_eq!(message(Problem::Refused), "Reddit refused this request");
		assert_eq!(message(Problem::EmptyFeed), "r/x has no subreddit that Reddit shows in a combined feed");
		assert_eq!(Problem::of("Reddit error 403 \"null\": \"Forbidden\""), Some(Problem::Refused));
		assert_eq!(Problem::of("Reddit error 403 WIKI_DISABLED: Forbidden"), None);
		assert_eq!(Problem::Private.message(None), "This subreddit is a private community");
		assert_eq!(message(Problem::UserSuspended), "u/x has been suspended");
		assert_eq!(message(Problem::UserNotFound), "u/x does not exist");
		assert_eq!(Problem::UserSuspended.message(None), "This user has been suspended");
	}

	#[test]
	fn test_codes_map_back() {
		for problem in Problem::ALL {
			assert_eq!(Problem::of(problem.code()), Some(problem));
		}
		assert_eq!(Problem::of("gold_only"), Some(Problem::PremiumOnly));
		assert_eq!(Problem::of("r/x not found"), None);
	}

	#[test]
	fn test_hidden() {
		assert_eq!(Problem::hidden(true, None), Problem::Nsfw);
		assert_eq!(Problem::hidden(false, None), Problem::AgeRestricted);
		assert_eq!(Problem::hidden(false, Some("gated")), Problem::Gated);
		assert_eq!(Problem::hidden(false, Some("banned")), Problem::Banned);
		assert_eq!(Problem::hidden(false, Some("gold_only")), Problem::PremiumOnly);
		assert_eq!(Problem::hidden(false, Some("Reddit refused this request | /r/x/about.json")), Problem::SessionRequired);
	}

	#[test]
	fn test_of_user() {
		let no_posts = "UserSubmittedPosts returned no posts";
		assert_eq!(Problem::of_user(no_posts, Some("suspended")), Some(Problem::UserSuspended));
		assert_eq!(Problem::of_user(no_posts, Some("user_not_found")), Some(Problem::UserNotFound));
		assert_eq!(Problem::of_user("suspended", None), Some(Problem::UserSuspended));
		let refused = "Reddit refused this request | /user/x/about.json";
		assert_eq!(
			Problem::of_user("Reddit refused this request | /user/x/overview.json", Some(refused)),
			Some(Problem::Refused)
		);
		assert_eq!(Problem::of_user(no_posts, Some(refused)), None);
		assert_eq!(Problem::of_user(no_posts, None), None);
	}

	#[test]
	fn test_of_feed() {
		assert_eq!(Problem::of_feed("session_required", false, None), Some(Problem::AgeRestricted));
		assert_eq!(Problem::of_feed("session_required", false, Some("gold_only")), Some(Problem::PremiumOnly));
		assert_eq!(Problem::of_feed("quarantined", false, None), Some(Problem::Quarantined));
		assert_eq!(
			Problem::of_feed("Reddit refused this request | /r/x/hot.json", false, Some("banned")),
			Some(Problem::Banned)
		);
		assert_eq!(Problem::of_feed("Reddit refused this request | /r/x/hot.json", false, None), Some(Problem::Refused));
		assert_eq!(Problem::of_feed("No posts found", true, None), None);
	}

	#[test]
	fn test_every_anchor_is_a_heading_in_errors_md() {
		let anchors: Vec<String> = include_str!("../ERRORS.md")
			.lines()
			.filter_map(|line| line.strip_prefix("## "))
			.map(|heading| heading.to_lowercase().replace(' ', "-"))
			.collect();
		for problem in Problem::ALL {
			assert!(
				anchors.iter().any(|anchor| anchor == problem.anchor()),
				"ERRORS.md has no heading for #{}",
				problem.anchor()
			);
			assert!(problem.help_url().ends_with(&format!("/blob/main/ERRORS.md#{}", problem.anchor())));
		}
	}
}
