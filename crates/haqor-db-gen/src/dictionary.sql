-- Rebuild all dictionary English from the Haqor articles. The caller owns
-- the transaction. Keep morphology, spelling keys and reviewed token English.
DELETE FROM surface_entry WHERE key GLOB 'haqor:*';
DELETE FROM entry_root WHERE key GLOB 'haqor:*';
DELETE FROM lexicon_entry WHERE key GLOB 'haqor:*';
DROP TABLE IF EXISTS haqor_dictionary;
DROP TABLE IF EXISTS haqor_dictionary_link;
CREATE TABLE haqor_dictionary(
    id TEXT NOT NULL, lexeme INTEGER NOT NULL, lemma TEXT NOT NULL,
    gloss TEXT NOT NULL, summary TEXT NOT NULL, PRIMARY KEY(id,lexeme)
) WITHOUT ROWID;
-- -1 denotes the whole root. A name has just its own article.
INSERT INTO haqor_dictionary
SELECT id,-1,root,coalesce(json_extract(json,'$.gloss'),''),coalesce(json_extract(json,'$.summary'),'')
FROM haqor_lexicon;
CREATE TEMP TABLE article_words AS
SELECT h.id,w.key AS lexeme,w.value AS body FROM haqor_lexicon h,json_each(h.json,'$.words') w;
-- Keep the packed array position used by readers in sync on both translation
-- and lexicon refreshes. Names use their single implicit word 0.
CREATE TEMP TABLE word_positions AS
SELECT id,coalesce(json_extract(body,'$.word_id'),lexeme) AS word_id,lexeme FROM article_words;
CREATE UNIQUE INDEX temp.word_position_id ON word_positions(id,word_id);
UPDATE word_info AS i SET lexeme=p.lexeme FROM word_positions p
 WHERE i.entry_id=p.id AND i.review_word_id=p.word_id AND i.lexeme IS NOT p.lexeme;
UPDATE nt_word AS n SET lexeme=p.lexeme FROM word_positions p
 WHERE n.entry_id=p.id AND n.review_word_id=p.word_id AND n.lexeme IS NOT p.lexeme;
DROP TABLE word_positions;
INSERT INTO haqor_dictionary
SELECT id,lexeme,json_extract(body,'$.lemma'),json_extract(body,'$.gloss'),
       coalesce(json_extract(body,'$.summary'),'') FROM article_words;
INSERT INTO haqor_dictionary
SELECT id,0,json_extract(json,'$.name'),
       trim(coalesce(json_extract(json,'$.english'),'') || '; ' || coalesce(json_extract(json,'$.gloss'),''),'; '),
       coalesce(json_extract(json,'$.summary'),'') FROM haqor_lexicon_name;

-- Word keys identify spelling and morphology, never the source of English.
CREATE TABLE haqor_dictionary_link(
    language TEXT NOT NULL, key TEXT NOT NULL, id TEXT NOT NULL, lexeme INTEGER NOT NULL,
    PRIMARY KEY(language,key,id,lexeme)
) WITHOUT ROWID;
INSERT OR IGNORE INTO haqor_dictionary_link
SELECT 'hebrew',b.value,w.id,w.lexeme FROM article_words w,json_each(w.body,'$.bdb') b;
INSERT OR IGNORE INTO haqor_dictionary_link
SELECT 'aramaic',w.lexeme_id,n.entry_id,n.lexeme
FROM nt_word n JOIN syriac_word w USING(word_id)
JOIN haqor_dictionary d ON d.id=n.entry_id AND d.lexeme=n.lexeme
WHERE w.lexeme_id IS NOT NULL;
INSERT OR IGNORE INTO haqor_dictionary_link
SELECT 'hebrew',e.key,i.entry_id,0 FROM word_info i
JOIN haqor_lexicon_name n ON n.id=i.entry_id
JOIN surface_entry se USING(surface_id) JOIN lexicon_entry e USING(key)
WHERE e.pos LIKE 'n.pr%';
CREATE INDEX idx_haqor_article ON haqor_dictionary_link(id,lexeme);

-- Some reviewed words have no separate spelling key (for example לִפְנֵי).
-- Give these their own concordance links, limited to the reviewed forms.
CREATE TEMP TABLE missing_forms AS
SELECT 'haqor:'||d.id||':'||d.lexeme AS key,d.id,d.lexeme,d.lemma,i.root,
       i.surface_id,CASE WHEN n.id IS NOT NULL THEN 'n.pr' ELSE c.part_of_speech END AS pos,
       count(*) AS uses
FROM word_info i JOIN haqor_dictionary d ON d.id=i.entry_id AND d.lexeme=i.lexeme
JOIN morph_cell c USING(cell_id) LEFT JOIN haqor_lexicon_name n ON n.id=d.id
WHERE i.flags&4 AND i.root<>'' AND NOT EXISTS (
 SELECT 1 FROM haqor_dictionary_link l WHERE l.language='hebrew' AND l.id=d.id AND l.lexeme=d.lexeme)
GROUP BY d.id,d.lexeme,i.root,i.surface_id,pos;
INSERT INTO haqor_dictionary_link SELECT DISTINCT 'hebrew',key,id,lexeme FROM missing_forms;
INSERT INTO lexicon_entry(key,root,word,norm,cons,pos,kind)
WITH ranked AS (
 SELECT m.*,s.cons,row_number() OVER(PARTITION BY key ORDER BY s.text=lemma DESC,
    uses DESC,m.surface_id,root,pos) AS rn FROM missing_forms m JOIN surface s USING(surface_id)
)
SELECT key,root,lemma,lemma,cons,pos,'' FROM ranked WHERE rn=1;
INSERT INTO entry_root(key,root,ord) SELECT key,root,0 FROM lexicon_entry WHERE key GLOB 'haqor:*';
INSERT INTO surface_entry SELECT DISTINCT surface_id,key FROM missing_forms;
DROP TABLE missing_forms;

-- Compatibility projections for the word sheet, tutor and occurrence lists.
UPDATE lexicon_entry AS e SET gloss=coalesce((
    SELECT group_concat(gloss,' · ') FROM (
      SELECT DISTINCT d.gloss FROM haqor_dictionary_link l
      JOIN haqor_dictionary d USING(id,lexeme)
      WHERE l.language='hebrew' AND l.key=e.key ORDER BY d.gloss
    )), '');
UPDATE entry_root AS e SET label=(
  SELECT d.gloss FROM haqor_lexicon_root r JOIN haqor_dictionary d ON d.id=r.id AND d.lexeme=-1
  WHERE r.root=e.root ORDER BY r.id LIMIT 1) WHERE label IS NOT NULL;
DELETE FROM syriac_gloss;
INSERT INTO syriac_gloss(lexeme_id,meaning,before,after)
SELECT DISTINCT cast(l.key AS INTEGER),d.gloss,'','' FROM haqor_dictionary_link l
JOIN haqor_dictionary d USING(id,lexeme) WHERE l.language='aramaic' AND d.gloss<>''
ORDER BY 1,2;
DELETE FROM word_gloss;
DELETE FROM surface_override;
UPDATE word SET gloss_id=NULL WHERE gloss_id IS NOT NULL;
DELETE FROM reader_gloss;

-- Generated analyses can be shared by many tokens. Use the most frequent
-- reviewed lexeme for this spelling and root, never a contextual rendering.
CREATE TEMP TABLE preferred AS
WITH counts AS (
  SELECT i.surface_id,i.root,d.gloss,count(*) AS n, c.part_of_speech AS pos
  FROM word_info i JOIN haqor_dictionary d ON d.id=i.entry_id AND d.lexeme=i.lexeme
  JOIN morph_cell c USING(cell_id)
  WHERE i.flags & 4 GROUP BY i.surface_id,i.root,d.gloss,c.part_of_speech
), ranked AS (
  SELECT *,row_number() OVER(PARTITION BY surface_id,root,pos ORDER BY n DESC,gloss) AS rn FROM counts
)
SELECT surface_id,root,pos,gloss,n FROM ranked WHERE rn=1;
CREATE UNIQUE INDEX temp.preferred_key ON preferred(surface_id,root,pos);
CREATE TEMP TABLE base_meaning AS
SELECT i.info_id,coalesce(p.gloss,
  (SELECT f.gloss FROM preferred f WHERE f.surface_id=i.surface_id AND f.pos=c.part_of_speech
   AND i.info_id=(SELECT info_id FROM surface WHERE surface_id=i.surface_id)
   ORDER BY f.n DESC,f.root LIMIT 1),
  -- A spelling shared with a name must not turn a verb card into that name.
  (SELECT e.gloss FROM lexicon_entry e
   WHERE c.part_of_speech='Verb' AND e.root=i.root AND e.pos='vb' AND e.gloss<>''
   ORDER BY e.key LIMIT 1),
  (SELECT f.gloss FROM preferred f WHERE f.surface_id=i.surface_id AND (i.root='' OR
    i.info_id=(SELECT info_id FROM surface WHERE surface_id=i.surface_id))
   ORDER BY f.n DESC,f.root,f.pos LIMIT 1),
  (SELECT e.gloss FROM surface_entry se JOIN lexicon_entry e USING(key)
   WHERE se.surface_id=i.surface_id AND e.root=i.root AND e.gloss<>'' ORDER BY e.key LIMIT 1),
  (SELECT d.gloss FROM haqor_lexicon_root r JOIN haqor_dictionary d ON d.id=r.id AND d.lexeme=-1
   WHERE r.root=i.root ORDER BY r.id LIMIT 1)) AS meaning
FROM word_info i JOIN morph_cell c USING(cell_id)
LEFT JOIN preferred p ON p.surface_id=i.surface_id AND p.root=i.root AND p.pos=c.part_of_speech
WHERE (i.flags & 4)=0;
UPDATE word_info SET gloss_id=NULL WHERE (flags & 4)=0;
DELETE FROM gloss WHERE gloss_id NOT IN (SELECT gloss_id FROM word_info WHERE gloss_id IS NOT NULL);
CREATE INDEX temp.base_meaning_id ON base_meaning(info_id);
CREATE INDEX idx_haqor_gloss_text ON gloss(text);
INSERT INTO gloss(text) SELECT DISTINCT meaning FROM base_meaning b WHERE meaning IS NOT NULL
AND NOT EXISTS(SELECT 1 FROM gloss WHERE text=b.meaning);
UPDATE word_info AS i SET gloss_id=(SELECT g.gloss_id FROM base_meaning b JOIN gloss g ON g.text=b.meaning
 WHERE b.info_id=i.info_id LIMIT 1) WHERE (flags & 4)=0;
DROP INDEX idx_haqor_gloss_text;
DROP TABLE temp.base_meaning;
DROP TABLE temp.preferred;

-- Only assign senses explicitly selected in Haqor's token reviews.
DELETE FROM word_sense;
DELETE FROM surface_sense;
DELETE FROM sense;
CREATE TEMP TABLE article_senses AS
WITH senses AS (
 SELECT w.id,w.lexeme,s.value AS body FROM article_words w,json_each(w.body,'$.senses') s
 UNION ALL
 SELECT w.id,w.lexeme,s.value FROM article_words w,json_each(w.body,'$.stems') t,json_each(t.value,'$.senses') s
)
SELECT row_number() OVER(ORDER BY id,lexeme,json_extract(body,'$.id')) AS sid,
       dense_rank() OVER(ORDER BY id,lexeme) AS lid,id,lexeme,
       json_extract(body,'$.id') AS name,json_extract(body,'$.gloss') AS meaning
FROM senses WHERE json_extract(body,'$.id') IS NOT NULL;
CREATE UNIQUE INDEX temp.article_sense_key ON article_senses(id,lexeme,name);
INSERT INTO word_sense
SELECT w.ref,w.position,s.sid FROM word w JOIN word_info i USING(info_id)
JOIN article_senses s ON s.id=i.entry_id AND s.lexeme=i.lexeme AND s.name=i.sense_id;
INSERT INTO sense
SELECT s.sid,s.lid,d.lemma,CASE WHEN json_extract(w.body,'$.lang')='arc' THEN 'aramaic' ELSE 'hebrew' END,
       d.gloss || ': ' || s.meaning,c.n
FROM article_senses s JOIN (SELECT sense_id,count(*) n FROM word_sense GROUP BY sense_id) c ON c.sense_id=s.sid
JOIN haqor_dictionary d USING(id,lexeme) JOIN article_words w USING(id,lexeme);
DROP TABLE temp.article_senses;
DROP TABLE temp.article_words;

-- Cards for names use the article's English name. Prefixes compose on the
-- bare name in the tutor. For suffixed prepositions without a standalone
-- analysis use the most common reviewed rendering of that exact spelling.
DROP TABLE IF EXISTS haqor_card;
CREATE TABLE haqor_card(surface TEXT PRIMARY KEY, name TEXT, gloss_id INTEGER) WITHOUT ROWID;
INSERT INTO haqor_card(surface,name)
SELECT s.text,min(json_extract(n.json,'$.english'))
FROM surface s JOIN word_info i USING(info_id) JOIN gloss g USING(gloss_id)
JOIN morph_cell c USING(cell_id) JOIN haqor_dictionary d ON d.gloss=g.text
JOIN haqor_lexicon_name n ON n.id=d.id
WHERE (s.lexical_class='proper' OR i.flags&2) AND coalesce(c.prefix,'') IN ('','הַ')
GROUP BY s.text;
INSERT OR IGNORE INTO haqor_card(surface,gloss_id)
WITH forms AS (
 SELECT s.text,i.gloss_id,count(*) AS n
 FROM word_info i JOIN surface s USING(surface_id) JOIN morph_cell c USING(cell_id)
 WHERE i.flags&4 AND c.part_of_speech='Preposition' AND c.obj_suffix<>''
 AND i.gloss_id IS NOT NULL GROUP BY s.text,i.gloss_id
), ranked AS (
 SELECT *,row_number() OVER(PARTITION BY text ORDER BY n DESC,gloss_id) AS rn FROM forms
)
SELECT text,gloss_id FROM ranked WHERE rn=1;

-- A rare proper-name reading must not displace the ordinary word in the
-- tutor. Keep the token's own classification for contextual lookups.
DROP TABLE IF EXISTS haqor_surface;
CREATE TABLE haqor_surface(surface_id INTEGER PRIMARY KEY, is_name INTEGER NOT NULL);
INSERT INTO haqor_surface
SELECT i.surface_id, 2*count(n.id)>count(*) AND coalesce(c.form,'')=''
FROM word_info i JOIN surface s USING(surface_id)
LEFT JOIN word_info base ON base.info_id=s.info_id
LEFT JOIN morph_cell c ON c.cell_id=base.cell_id
LEFT JOIN haqor_lexicon_name n ON n.id=i.entry_id
WHERE i.flags&4 GROUP BY i.surface_id;
DELETE FROM haqor_card WHERE name IS NOT NULL AND surface IN
 (SELECT s.text FROM surface s JOIN haqor_surface h USING(surface_id) WHERE NOT h.is_name);
