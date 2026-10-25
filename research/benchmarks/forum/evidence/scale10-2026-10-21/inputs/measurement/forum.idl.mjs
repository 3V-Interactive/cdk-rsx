export const idlFactory = ({ IDL }) => {
  const Category = IDL.Record({
    'id' : IDL.Nat64,
    'name' : IDL.Text,
    'description' : IDL.Text,
  });
  const Error = IDL.Variant({
    'Limit' : IDL.Null,
    'Invalid' : IDL.Null,
    'NotReady' : IDL.Null,
    'NotFound' : IDL.Null,
    'Unauthorized' : IDL.Null,
    'Conflict' : IDL.Null,
  });
  const Topic = IDL.Record({
    'id' : IDL.Nat64,
    'title' : IDL.Text,
    'created' : IDL.Nat64,
    'locked' : IDL.Bool,
    'post_count' : IDL.Nat64,
    'latest_post_id' : IDL.Nat64,
    'author_id' : IDL.Nat64,
    'category_id' : IDL.Nat64,
  });
  const Post = IDL.Record({
    'id' : IDL.Nat64,
    'created' : IDL.Nat64,
    'like_count' : IDL.Nat64,
    'body' : IDL.Text,
    'hidden' : IDL.Bool,
    'topic_id' : IDL.Nat64,
    'updated' : IDL.Nat64,
    'author_id' : IDL.Nat64,
  });
  const CreatedTopic = IDL.Record({ 'topic' : Topic, 'first_post' : Post });
  const Watched = IDL.Record({
    'topic' : Topic,
    'unread' : IDL.Bool,
    'last_read' : IDL.Nat64,
  });
  const User = IDL.Record({
    'id' : IDL.Nat64,
    'bio' : IDL.Text,
    'principal' : IDL.Principal,
    'username' : IDL.Text,
    'post_count' : IDL.Nat64,
    'display_name' : IDL.Text,
  });
  const Dashboard = IDL.Record({
    'watched' : IDL.Vec(Watched),
    'user' : User,
    'unread_watched' : IDL.Nat64,
  });
  const PostView = IDL.Record({ 'post' : Post, 'liked_by_me' : IDL.Bool });
  const TopicPage = IDL.Record({
    'topic' : Topic,
    'next' : IDL.Opt(IDL.Nat64),
    'posts' : IDL.Vec(PostView),
  });
  const TopicList = IDL.Record({
    'next' : IDL.Opt(IDL.Nat64),
    'items' : IDL.Vec(Topic),
  });
  const PostList = IDL.Record({
    'next' : IDL.Opt(IDL.Nat64),
    'items' : IDL.Vec(PostView),
  });
  const Profile = IDL.Record({
    'bio' : IDL.Text,
    'username' : IDL.Text,
    'display_name' : IDL.Text,
  });
  const Population = IDL.Record({
    'categories' : IDL.Nat64,
    'likes' : IDL.Nat64,
    'topics' : IDL.Nat64,
    'users' : IDL.Nat64,
    'posts' : IDL.Nat64,
  });
  const SeedRequest = IDL.Record({
    'count' : IDL.Nat32,
    'start' : IDL.Nat64,
    'phase' : IDL.Variant({
      'Likes' : IDL.Null,
      'Users' : IDL.Null,
      'Posts' : IDL.Null,
      'Topics' : IDL.Null,
      'Categories' : IDL.Null,
    }),
    'config' : Population,
  });
  const Stats = IDL.Record({
    'categories' : IDL.Nat64,
    'next_post' : IDL.Nat64,
    'next_user' : IDL.Nat64,
    'watches' : IDL.Nat64,
    'next_category' : IDL.Nat64,
    'likes' : IDL.Nat64,
    'next_topic' : IDL.Nat64,
    'topics' : IDL.Nat64,
    'read_positions' : IDL.Nat64,
    'users' : IDL.Nat64,
    'posts' : IDL.Nat64,
    'sequence' : IDL.Nat64,
  });
  const LikeState = IDL.Record({
    'like_count' : IDL.Nat64,
    'liked' : IDL.Bool,
  });
  const CategoryAudit = IDL.Record(Object.fromEntries(['category_id','posts','visible_posts','body_bytes','words','likes'].map(k=>[k,IDL.Nat64])));
  const ContentAudit = IDL.Record({...Object.fromEntries(['scanned_posts','through_post','distinct_authors','body_bytes','words','likes','checksum'].map(k=>[k,IDL.Nat64])),next:IDL.Opt(IDL.Nat64),categories:IDL.Vec(CategoryAudit)});
  const TopicSummary = IDL.Record(Object.fromEntries(['topic_id','posts','visible_posts','latest_post_id','body_bytes','words','likes','checksum'].map(k=>[k,IDL.Nat64])));
  const AuthorSummary = IDL.Record(Object.fromEntries(['user_id','posts','visible_posts','body_bytes','words','likes_received','watches','unread_watched','checksum'].map(k=>[k,IDL.Nat64])));
  const maintenance = Row=>IDL.Record({scanned_posts:IDL.Nat64,previous_rows:IDL.Nat64,previous_checksum:IDL.Nat64,rows:IDL.Vec(Row),next:IDL.Opt(IDL.Nat64)});
  return IDL.Service({
    audit_content: IDL.Func([IDL.Nat64,IDL.Nat32],[IDL.Variant({Ok:ContentAudit,Err:Error})],['query']),
    reconcile_topics: IDL.Func([IDL.Nat64,IDL.Nat32],[IDL.Variant({Ok:maintenance(TopicSummary),Err:Error})],[]),
    rollup_authors: IDL.Func([IDL.Nat64,IDL.Nat32],[IDL.Variant({Ok:maintenance(AuthorSummary),Err:Error})],[]),
    'create_category' : IDL.Func(
        [IDL.Text, IDL.Text],
        [IDL.Variant({ 'Ok' : Category, 'Err' : Error })],
        [],
      ),
    'create_topic' : IDL.Func(
        [IDL.Nat64, IDL.Text, IDL.Text],
        [IDL.Variant({ 'Ok' : CreatedTopic, 'Err' : Error })],
        [],
      ),
    'dashboard' : IDL.Func(
        [],
        [IDL.Variant({ 'Ok' : Dashboard, 'Err' : Error })],
        ['query'],
      ),
    'edit_post' : IDL.Func(
        [IDL.Nat64, IDL.Text],
        [IDL.Variant({ 'Ok' : Post, 'Err' : Error })],
        [],
      ),
    'get_post' : IDL.Func(
        [IDL.Nat64],
        [IDL.Variant({ 'Ok' : PostView, 'Err' : Error })],
        ['query'],
      ),
    'get_topic' : IDL.Func(
        [IDL.Nat64, IDL.Nat64, IDL.Nat32],
        [IDL.Variant({ 'Ok' : TopicPage, 'Err' : Error })],
        ['query'],
      ),
    'get_user' : IDL.Func(
        [IDL.Nat64],
        [IDL.Variant({ 'Ok' : User, 'Err' : Error })],
        ['query'],
      ),
    'list_topics' : IDL.Func(
        [IDL.Nat64, IDL.Nat64, IDL.Nat32],
        [IDL.Variant({ 'Ok' : TopicList, 'Err' : Error })],
        ['query'],
      ),
    'list_user_posts' : IDL.Func(
        [IDL.Nat64, IDL.Nat64, IDL.Nat32],
        [IDL.Variant({ 'Ok' : PostList, 'Err' : Error })],
        ['query'],
      ),
    'mark_read' : IDL.Func(
        [IDL.Nat64, IDL.Nat64],
        [IDL.Variant({ 'Ok' : IDL.Nat64, 'Err' : Error })],
        [],
      ),
    'noop' : IDL.Func([], [], []),
    'register' : IDL.Func(
        [Profile],
        [IDL.Variant({ 'Ok' : User, 'Err' : Error })],
        [],
      ),
    'reply' : IDL.Func(
        [IDL.Nat64, IDL.Text],
        [IDL.Variant({ 'Ok' : Post, 'Err' : Error })],
        [],
      ),
    'seed_batch' : IDL.Func(
        [SeedRequest],
        [IDL.Variant({ 'Ok' : Stats, 'Err' : Error })],
        [],
      ),
    'set_hidden' : IDL.Func(
        [IDL.Nat64, IDL.Bool],
        [IDL.Variant({ 'Ok' : IDL.Bool, 'Err' : Error })],
        [],
      ),
    'set_like' : IDL.Func(
        [IDL.Nat64, IDL.Bool],
        [IDL.Variant({ 'Ok' : LikeState, 'Err' : Error })],
        [],
      ),
    'set_locked' : IDL.Func(
        [IDL.Nat64, IDL.Bool],
        [IDL.Variant({ 'Ok' : IDL.Bool, 'Err' : Error })],
        [],
      ),
    'set_watch' : IDL.Func(
        [IDL.Nat64, IDL.Bool],
        [IDL.Variant({ 'Ok' : IDL.Bool, 'Err' : Error })],
        [],
      ),
    'stats' : IDL.Func([], [Stats], ['query']),
    'update_profile' : IDL.Func(
        [IDL.Text, IDL.Text],
        [IDL.Variant({ 'Ok' : User, 'Err' : Error })],
        [],
      ),
  });
};
export const init = ({ IDL }) => { return []; };
