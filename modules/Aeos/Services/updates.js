.pragma library

var hour = 3600000;
var day = 24 * hour;
/** Time between checks. */
var intervals = {
    daily: day,
    weekly: 7 * day,
    monthly: 30 * day
};
var reminders = [
    {
        id: "hour",
        label: "In one hour",
        delay: hour
    },
    {
        id: "fourHours",
        label: "In four hours",
        delay: 4 * hour
    },
    {
        id: "tomorrow",
        label: "Tomorrow",
        delay: day
    },
    {
        id: "week",
        label: "In one week",
        delay: 7 * day
    },
    {
        id: "signIn",
        label: "At next sign-in",
        delay: 0
    }
];

/** What the shell remembers about updates. The updater keeps everything else. */
function initial() {
    return {
        skipped: "",
        announced: "",
        reportedFailure: "",
        remindAt: 0,
        remindAfterSignIn: 0,
        invited: false
    };
}

function valid(prompts) {
    const expected = initial();
    return prompts !== null && typeof prompts === "object" && Object.keys(expected).every(key => typeof prompts[key] === typeof expected[key]);
}

function frequency(channel, chosen) {
    return channel === "nightly" ? "daily" : chosen;
}

/** Checked is in seconds since 1970, or null. A check in the future means the clock changed. */
function isDue(checked, frequency, now) {
    if (checked === null || checked * 1000 > now)
        return true;
    return now - checked * 1000 >= intervals[frequency];
}

/** Failed requests wait 15 minutes, then twice as long each time, up to a day. */
function retryDelay(failures) {
    return Math.min(hour / 4 * Math.pow(2, failures - 1), day);
}

function remind(id, now, signedIn) {
    const reminder = reminders.find(entry => entry.id === id);
    return {
        remindAt: reminder.delay ? now + reminder.delay : 0,
        remindAfterSignIn: reminder.delay ? 0 : signedIn ?? 0
    };
}

function isWaiting(prompts, now, signedIn) {
    if (prompts.remindAfterSignIn)
        return prompts.remindAfterSignIn === signedIn;
    return prompts.remindAt > now;
}

function megabytes(bytes) {
    return (bytes / 1000000).toFixed(1);
}

/** Turns Markdown release notes into plain lines, so nothing in them can load an image or a page. */
function noteLines(markdown) {
    const plain = text => text.replace(/!?\[([^\]]*)\]\([^)]*\)/g, "$1").replace(/<[^>]*>/g, "").replace(/`|\*\*/g, "").trim();
    return markdown.split(/\r?\n/).filter(line => line.trim()).map(line => {
        const heading = /^#+\s+(.*)$/.exec(line);
        const bullet = /^\s*[-*]\s+(.*)$/.exec(line);
        return {
            heading: heading !== null,
            text: heading ? plain(heading[1]) : bullet ? "\u2022 " + plain(bullet[1]) : plain(line)
        };
    });
}
