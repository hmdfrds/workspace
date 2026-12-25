# What makes software worth 1,000 dollars a seat

Linked names open the vendor's own page, seen 2026-12-24. [Letters] are dated sources, listed at the end. **Claim** = said by the seller. **Judgement** = mine.

## Yardstick: seven yes/no questions

1. **Does it do a job people cannot do by hand?** Tools that make programs readable without source code cost 1,099 to 8,599 a year ([IDA](https://hex-rays.com/pricing)).
2. **Is it worth more than 333 AI reviews?** [CodeRabbit](https://www.coderabbit.ai/pricing) sells a review with "Blast Radius: affected components" for 3 dollars, without a seat fee.
3. **Is it worth the price without AI usage included?** [Claude](https://claude.com/pricing), [Factory](https://factory.com/pricing) and [Paradev](https://paradev.com/pricing) mainly sell more usage at 1,200 to 2,400.
4. **Does a company lose something it can name without it?** GitLab's security and compliance tier is 56 % of recurring revenue and nine of its ten largest deals that quarter (claim) [A].
5. **Can the maker prove that code stays on the computer?** For work projects, security or privacy is the first reason to reject a tool; price is second [B].
6. **Can a team lead buy it without a director?** Sidekiq chose 1,000 a year to stay under the usual card limit (claim) [C]. That is per company. Ten seats here cost 10,000.
7. **Will ten strangers prepay the full price?** CodeSee and Vibe Kanban had thousands of free users and closed [D][E].

## 1. Prices, dollars per seat and year

| Product | Price | What it adds over the cheaper one |
|---|---|---|
| [New Relic Pro](https://newrelic.com/pricing) | 4,188 | Full monitoring screens (588) |
| [Visual Studio Enterprise](https://visualstudio.microsoft.com/vs/pricing/) | 5,999; renewal 2,569 | [Code maps, architecture checks](https://visualstudio.microsoft.com/vs/compare/) (1,200) |
| [IDA Pro](https://hex-rays.com/pricing) | 1,099; €4,999; 8,599 | Cloud, then local, then all decompilers |
| [Binary Ninja](https://binary.ninja/purchase/) | 1,799 once | Use at work, automation (199) |
| [JetBrains, all tools](https://www.jetbrains.com/all/) | 979; 1,069 from February [F] | All IDEs |
| [Figma Enterprise](https://www.figma.com/pricing/) | 1,080 | User provisioning, design-system tools (192) |
| [IcePanel Scale](https://icepanel.io/pricing) | 960 | Audit log, legal review, training (480) |
| [CodeRabbit Advanced](https://www.coderabbit.ai/pricing), old plan | 864 | Security review, blast radius (288) |
| [Claude Team premium](https://claude.com/pricing) | 1,200 | 5x usage (240) |
| [Factory Plus](https://factory.com/pricing) | 1,200 | 5x usage (240) |
| [Devin Max](https://devin.ai/pricing) | 2,400 | Higher quotas (240) |
| [Paradev Ultra](https://paradev.com/pricing) | 2,400 | More cloud hours (648) |
| [Greptile Core](https://www.greptile.com/pricing) | 1,200 | Unlimited light reviews, one developer |

In brackets: the cheaper tier.

- **Per month:** no public price near 1,000 found. The highest was 500 (Visual Studio, first year).
- **Once:** Binary Ninja, 1,799 to 5,499.
- **Seats are under pressure:** CodeRabbit and Greptile now charge per review or credit; [Augment](https://www.augmentcode.com/pricing) charges a flat team price.
- **Sign-on alone does not earn 1,000:** [Tuple](https://tuple.app/pricing) includes it at 360.

## 2. What buyers say they pay for

- **Compliance:** Indeed upgraded GitLab for "security, compliance, and governance" (claim) [A].
- **Time:** a study paid for by GitHub values faster development at 48.3 million and security and compliance at 9.3 million, for a model company (claim) [G].
- **Insurance:** companies buy certainty that the tool stays, says Sidekiq's maker (claim) [C].
- **Budget:** 178 engineering leaders, not a random sample: median AI spend is 45 dollars per developer and month. 1,000 a year is 83. Unclear return is the main blocker for 21 %, security review for 21 % [H].

## 3. Small makers

**Reached it**
- **IcePanel**, architecture diagrams: [nine people](https://www.ycombinator.com/companies/icepanel), 900 customers, 3.5 million a year (claim) [I].
- **Sidekiq**: one person, 2,000 customers [C], [995 per company](https://sidekiq.org/). A free library came first.
- **IDA**: began as [one engineer's tool](https://hex-rays.com/about-us).

**Failed or stayed cheap**
- **CodeSee**, code maps, closed February 2024: "we needed to make revenue faster and more consistently" [D].
- **Vibe Kanban**, managing agents, [30 a month](https://www.vibekanban.com/pricing), closed April 2026: "the vast majority are free users" [E].
- **Conductor**, parallel agents, joined Meta in November 2026; it announced its cloud's end, then withdrew that [J].
- **Sourcegraph**, code search, [ended its free and Pro AI plans](https://sourcegraph.com/blog/changes-to-cody-free-pro-and-enterprise-starter-plans) in July 2025. It now [starts at 16,000 a year](https://sourcegraph.com/pricing) per company.
- **Structure101**, code structure: bought by Sonar, [no longer sold](https://sonarsource.com/structure101/).
- **Burp Suite**: profitable for 17 years without investors [K], but costs only [499](https://portswigger.net/burp/pro).

Pattern (judgement): maps and agent managers fail when individuals like them but no company needs them.

## 4. What a company checks

Question lists ask about sign-on, activity logs, protected builds and updates, a parts list, and AI training on customer data [L]. The US agency CISA tells buyers to ask for sign-on "at no additional cost" [S]. In the EU, makers must already report exploited flaws; parts lists and secure updates follow on 11 December 2027 [M]. Whether this law covers this product was not checked.

**First ten customers** (judgement; no survey found): signed updates, one page on what leaves the computer, a parts list with licences, a named support and security contact.

**Later:** a SOC 2 audit report, when a large buyer demands it [N]; user provisioning, audit-log export and custom contracts, which Paradev and IcePanel keep for top tiers.

**Uncertain:** sign-on. One article says its absence blocks more start-up deals than audit gaps, without data [O].

## 5. Open source plus paid seats

| Example | Licence | What is paid |
|---|---|---|
| [Sidekiq](https://sidekiq.org/) | LGPL core, commercial extras | Reliability, support |
| [GitLab](https://gitlab.com/gitlab-org/gitlab/-/raw/master/LICENSE) | MIT, own licence for `ee/` | Security, compliance |
| [Zed](https://zed.dev/pricing) | [GPL-3.0](https://raw.githubusercontent.com/zed-industries/zed/main/README.md) | Policies, roles: 360 |
| [Paradev](https://paradev.com) | MIT | Cloud hours, sign-on, audit log |
| [Binary Ninja](https://binary.ninja/faq/) | Closed; API is MIT | The app |

Here, the only fully open app above 1,000 sells cloud hours.

## 6. Proving willingness to pay early

- **Tuple** sold annual plans before the product existed: first at 149, later 599 to 799. Its first ten customers came from one founder community. The founder already had about 10,000 followers [P].
- **Sidekiq** charged about eight months after the free release; five to ten customers bought almost at once [Q].
- **[Swimm](https://swimm.io/pricing)** sells a one-week sample on the customer's own code, credited to the next contract. Price not shown.

## What I could not find out

- SciTools Understand, the closest desktop product: its price page refused access. A third party reports 1,200 to 1,440 [R].
- GitLab Ultimate, Cursor, Conductor and NDepend prices: not shown or redirected.
- Why Sourcetrail and Terragon stopped.
- Discounts, renewals, or a neutral survey of why buyers pay 1,000.
- Whether anyone pays 1,000 to understand AI changes: not proven either way.
- Pages were read through a summarising tool. I checked the main prices and quotes in the raw pages, not every line.

## Sources

- A: [GitLab Q4 2026 earnings call](https://www.fool.com/earnings/call-transcripts/2026/03/03/gitlab-gtlb-q4-2026-earnings-call-transcript/), 2026-03-03
- B: [Stack Overflow survey: Work](https://survey.stackoverflow.co/2025/work), 2025
- C: [Startups For the Rest of Us 661](https://www.startupsfortherestofus.com/episodes/episode-661-millions-in-revenue-as-a-one-person-software-company), 2023-05
- D: [CodeSee closes its doors](https://www.linkedin.com/feed/update/urn:li:activity:7163970333912289281), 2024-02-15
- E: [Goodbye bloop](https://www.vibekanban.com/blog/shutdown), 2026-04-10
- F: [JetBrains raises All Products Pack](https://itassetmanagement.net/itam-news/jetbrains-raises-all-products-pack-to-1069-per-user-from-1-february-2027/), 2026-11-30
- G: [Forrester Spotlight](https://tei.forrester.com/go/GitHub/GitHubAdvancedSecuritySpotlight/?lang=en-us), 2025-07
- H: [CodeNinety benchmark](https://codeninety.com/research/ai-coding-tools-spend-adoption-benchmark-2026), 2026-12-18
- I: [Our journey to 3.5 mil](https://icepanel.io/blog/update-our-journey-to-3-5-mil), 2026-07-28
- J: [Conductor is joining Meta](https://www.gitkraken.com/blog/conductor-is-joining-meta-what-that-means-if-you-run-parallel-agents), 2026-11-09
- K: [PortSwigger swallows $112M](https://techcrunch.com/2024/06/27/portswigger-the-company-behind-the-burp-suite-of-security-testing-tools-swallows-112m), 2024-06-27
- L: [Vendor questionnaire template](https://rfphub.com/template/free-vendor-security-questionnaire-template/), 2026-11-15
- M: [Regulation (EU) 2024/2847](https://eur-lex.europa.eu/eli/reg/2024/2847/oj/eng), 2024
- N: [SOC2 starting seven](https://www.latacora.com/blog/2020/03/12/soc2-starting-seven/), 2020-03-12
- O: [Security questionnaire without SOC 2](https://startupfortune.com/how-to-answer-security-questionnaire-without-soc-2-and-still-close-the-deal/), 2026-12-11
- P: [How Tuple Did It](https://microconf.squarespace.com/latest/how-to-validate-your-startup-idea), 2022-11-09
- Q: [Sidekiq, open core, solo](https://builtplain.com/sidekiq-open-core-solo/), 2026-08-04
- R: [Code visualization tools](https://codeintelligently.com/blog/best-code-visualization-tools), 2026-12
- S: [Secure by Demand Guide](https://www.cisa.gov/resources-tools/resources/secure-demand-guide), 2024-08
