// Keeps one discussion per printer profile in the "Printers" category: a 👍 on it means "this printed
// fine for me", a 👎 and a comment mean it didn't. The website counts those reactions to light up
// its printer map, and finds each printer's discussion by the marker comment at the top of the body.
//
// Creates the discussion for a new profile, and rewrites the title and body when the profile's name
// changes. Never deletes: a removed profile keeps its discussion and its history.
//
// An edit needs the owner's token: run it by hand when the workflow warns that it was refused.
//
// Usage: GITHUB_TOKEN=... node .github/scripts/printer-discussions.mjs [--dry-run]
// The category has to exist first (Settings › Discussions; API can't create one), in the
// Announcement format so that only maintainers open threads in it and everybody else can react.
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const [OWNER, NAME] = (process.env.GITHUB_REPOSITORY ?? 'vvvlladimir/Encrust').split('/');
const CATEGORY = process.env.CATEGORY ?? 'printers';
const DIR = 'assets/profiles/printers';
const DRY = process.argv.includes('--dry-run');
const TOKEN = process.env.GITHUB_TOKEN ?? process.env.GH_TOKEN;
if (!TOKEN) throw new Error('GITHUB_TOKEN is not set');

const MARKER = /<!-- encrust-printer: ([a-z0-9-]+) -->/;
const str = (src, key) => src.match(new RegExp(`^${key}\\s*=\\s*"([^"]*)"`, 'm'))?.[1];

async function gql(query, variables = {}) {
  const res = await fetch('https://api.github.com/graphql', {
    method: 'POST',
    headers: { authorization: `bearer ${TOKEN}`, 'content-type': 'application/json' },
    body: JSON.stringify({ query, variables }),
  });
  const json = await res.json();
  if (!res.ok || json.errors) {
    const error = new Error(JSON.stringify(json.errors ?? json));
    error.forbidden = json.errors?.some((e) => e.type === 'FORBIDDEN') ?? false;
    throw error;
  }
  return json.data;
}

const profiles = readdirSync(DIR)
  .filter((f) => f.endsWith('.toml'))
  .map((f) => {
    const src = readFileSync(join(DIR, f), 'utf8');
    const slug = f.replace(/\.toml$/, '');
    return { slug, title: `${str(src, 'manufacturer')} ${str(src, 'name')}` };
  });

const body = ({ slug, title }) => `<!-- encrust-printer: ${slug} -->
**Printed something on the ${title} with Encrust?**

- **It worked:** give this post a 👍. That's all it takes, one per person.
- **It didn't:** a 👎, and a comment with what went wrong: the Encrust version, the resin, and what came off the plate.

The more 👍 a printer has, the brighter it shows on the Encrust website's printer map. The numbers behind it are in [the profile](https://github.com/${OWNER}/${NAME}/blob/main/${DIR}/${slug}.toml); if one of them is wrong, [say so in an issue](https://github.com/${OWNER}/${NAME}/issues/new?template=printer-profile.yml).

This thread is for print results. Questions go to [Q&A](https://github.com/${OWNER}/${NAME}/discussions/categories/q-a), ideas to [Ideas](https://github.com/${OWNER}/${NAME}/discussions/categories/ideas). Please write in English if you can; a machine translation is fine.
`;

const { repository: repo } = await gql(
  `query($owner: String!, $name: String!) {
    repository(owner: $owner, name: $name) { id discussionCategories(first: 50) { nodes { id slug } } }
  }`,
  { owner: OWNER, name: NAME },
);
const category = repo.discussionCategories.nodes.find((c) => c.slug === CATEGORY);
if (!category) throw new Error(`No discussion category "${CATEGORY}" in ${OWNER}/${NAME}: create it first (Announcement format)`);

const existing = new Map();
for (let after = null; ; ) {
  const { repository } = await gql(
    `query($owner: String!, $name: String!, $category: ID!, $after: String) {
      repository(owner: $owner, name: $name) {
        discussions(first: 100, after: $after, categoryId: $category) {
          nodes { id number title body }
          pageInfo { hasNextPage endCursor }
        }
      }
    }`,
    { owner: OWNER, name: NAME, category: category.id, after },
  );
  for (const d of repository.discussions.nodes) {
    const slug = d.body.match(MARKER)?.[1];
    if (slug) existing.set(slug, d);
  }
  if (!repository.discussions.pageInfo.hasNextPage) break;
  after = repository.discussions.pageInfo.endCursor;
}

// GitHub's secondary rate limit punishes bursts of content.
const pause = () => new Promise((r) => setTimeout(r, 1500));

let created = 0;
let updated = 0;
let refused = 0;
for (const p of profiles) {
  const d = existing.get(p.slug);
  const text = body(p);
  if (!d) {
    console.log(`create  ${p.slug}`);
    if (!DRY) {
      await gql(
        `mutation($repo: ID!, $category: ID!, $title: String!, $body: String!) {
          createDiscussion(input: { repositoryId: $repo, categoryId: $category, title: $title, body: $body }) { discussion { number } }
        }`,
        { repo: repo.id, category: category.id, title: p.title, body: text },
      );
      await pause();
    }
    created++;
  } else if (d.title !== p.title || d.body.trim() !== text.trim()) {
    console.log(`update  ${p.slug} (#${d.number})`);
    // GitHub refuses a workflow's token this edit; a refusal must not stop new profiles below.
    if (!DRY && refused === 0) {
      try {
        await gql(
          `mutation($id: ID!, $title: String!, $body: String!) {
            updateDiscussion(input: { discussionId: $id, title: $title, body: $body }) { discussion { number } }
          }`,
          { id: d.id, title: p.title, body: text },
        );
        await pause();
      } catch (error) {
        if (!error.forbidden) throw error;
        refused = 1;
      }
    } else if (refused > 0) {
      refused++;
    }
    if (refused > 0) continue;
    updated++;
  }
}
console.log(`${profiles.length} profiles: ${created} created, ${updated} updated, ${refused} refused${DRY ? ' (dry run)' : ''}`);
if (refused > 0) {
  console.log(
    `::warning::This token may not edit ${refused} discussions. Run it as the owner: ` +
      'GITHUB_TOKEN=$(gh auth token) node .github/scripts/printer-discussions.mjs',
  );
}
