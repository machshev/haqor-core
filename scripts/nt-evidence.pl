#!/usr/bin/env perl
# Builds doc/nt-original-language/evidence/ from the book files in the folder
# above it: every item in passage order, with the Greek and Peshitta text, the
# case and the reply, and WITHOUT the strength ratings or verdicts.
# Also writes complete lists that nobody selected (names, explained words).
# Run from the repository root: perl scripts/nt-evidence.pl
use strict; use warnings; use utf8; use open qw(:std :encoding(UTF-8));
my $dir='doc/nt-original-language'; my $out="$dir/evidence";
my @names=('Matthew','Mark','Luke','John','Acts','Romans','1 Corinthians','2 Corinthians','Galatians','Ephesians','Philippians','Colossians','1 Thessalonians','2 Thessalonians','1 Timothy','2 Timothy','Titus','Philemon','Hebrews','James','1 Peter','2 Peter','1 John','2 John','3 John','Jude','Revelation');
my @code=qw(MAT MRK LUK JHN ACT ROM 1CO 2CO GAL EPH PHP COL 1TH 2TH 1TI 2TI TIT PHM HEB JAS 1PE 2PE 1JN 2JN 3JN JUD REV);
my %bk; $bk{lc $names[$_]}=40+$_ for 0..26;
my %ab=('matt'=>40,'mt'=>40,'mk'=>41,'lk'=>42,'jn'=>43,'rom'=>45,'1 cor'=>46,'2 cor'=>47,'gal'=>48,'eph'=>49,'phil'=>50,'col'=>51,'1 thess'=>52,'2 thess'=>53,'1 tim'=>54,'2 tim'=>55,'phlm'=>57,'heb'=>58,'jas'=>59,'1 pet'=>60,'2 pet'=>61,'1 jn'=>62,'2 jn'=>63,'3 jn'=>64,'rev'=>66);
%bk=(%bk,%ab);
my $alt=join '|',map{quotemeta}sort{length $b<=>length $a}keys %bk;
my %single=map{$_=>1}(57,63,64,65);
sub q_ { my($db,$sql)=@_; open my $f,'-|:encoding(UTF-8)','sqlite3','-readonly','-separator',"\t",$db,$sql or die; my @r=<$f>; chomp @r; close $f; die "sqlite failed on $db" if $?; map{[split /\t/,$_,-1]}@r }
sub fin { my $s=shift; $s=~tr/ךםןףץ/כמנפצ/; $s=~s/([כמנפצ])(?=\s|$|-)/my $c=$1;$c=~tr|כמנפצ|ךםןףץ|;$c/ge; $s }
my(%gr,%sy,%en);
push @{$gr{$_->[0]}},$_->[1] for q_('data/haqor.db','select ref,word from greek_word order by ref,position');
push @{$sy{($_->[0]<<16)|($_->[1]<<8)|$_->[2]}},$_->[3] for q_('data/sedra.db','select book,chapter,verse,strWord from occurrences o join words w using(keyWord) order by o.rowid');
open my $t,'<','src_texts/Haqor-Peshitta/translation.tsv' or die; while(<$t>){chomp; my($b,$cv,$x)=split /\t/; next unless $cv && $cv=~/^(\d+):(\d+)$/; my $r=($b<<16)|($1<<8)|$2; $x=~s/\[([^]|]*)\|[\d, ]+\]/$1/g; $en{$r}=$x}
sub refs { my($s,$def)=@_; my @r; my $b=$def; my $c; my $skip=0;
  $s=~s/[*]//g; $s=~s/\x{2013}/-/g;
  while($s=~/\G(?:(?<bk>(?i:$alt))\b\.?(?=\s+\d)|(?<cl>\))|(?<w>[A-Z][a-z]+)|(?<c>\d+):(?<v>\d+)[a-d]?(?:-(?:(?<c2>\d+):)?(?<v2>\d+))?|(?<sep>[,]\s*)(?<n>\d+)[a-d]?(?:-(?<n2>\d+))?(?![:\d])|(?<![\d:])(?<vv>\d+)(?:-(?<vv2>\d+))?(?![:\d])|.)/gs){
    if(defined $+{bk}){$b=$bk{lc $+{bk}};$skip=0;$c=undef}
    elsif(defined $+{cl}){$b=$def;$skip=0}
    elsif(defined $+{w}){ $skip=1 if $+{w}=~/^(Gen|Exod|Lev|Num|Deut|Josh|Judg|Sam|Kings|Chr|Ezra|Neh|Esth|Job|Ps|Prov|Eccl|Song|Isa|Jer|Lam|Ezek|Dan|Hos|Joel|Amos|Obad|Jonah|Mic|Nah|Hab|Zeph|Hag|Zech|Mal|Jastrow|Burkitt|Eusebius)/}
    elsif($skip){}
    elsif(defined $+{c}){ my($cc,$v,$v2,$c2)=($+{c},$+{v},$+{v2},$+{c2}); $c=$cc; $v2=$v if !defined $v2||defined $c2; push @r,map{($b<<16)|($c<<8)|$_}$v..$v2 if $v2>=$v && $v2<200}
    elsif(defined $+{n}&&defined $c){my($v,$v2)=($+{n},$+{n2}//$+{n}); push @r,map{($b<<16)|($c<<8)|$_}$v..$v2 if $v2>=$v&&$v2<200}
    elsif(defined $+{vv}&&$single{$b}){my($v,$v2)=($+{vv},$+{vv2}//$+{vv}); push @r,map{($b<<16)|256|$_}$v..$v2 if $v2>=$v&&$v2<30}
  }
  my %s; grep{!$s{$_}++ && $gr{$_}}@r }
sub name { my $r=shift; $names[($r>>16)-40].' '.(($r>>8)&255).':'.($r&255) }
sub cells { my $l=shift; $l=~s/^\|\s*//; $l=~s/\s*\|\s*$//; my @c=split /(?<!\\)\|/,$l,-1; s/^\s+|\s+$//g for @c; @c }
my @tsv; my $total=0; my %count;
for my $i(0..26){ my $n=40+$i; my($f)=glob("$dir/$n-*.md"); die "no file for $n" unless $f;
  open my $h,'<',$f or die; my @l=<$h>; chomp @l; my($sec,$sub,@hd)=('',''); my @it; my $on=0;
  for(my $k=0;$k<@l;$k++){ my $x=$l[$k];
    if($x=~/^## (.*)/){$sec=$1;$sub='';@hd=();$on=$sec!~/^(Coverage|What would settle|Control profile|Weighing it)/;next}
    if($x=~/^### (.*)/){$sub=$1;@hd=();next}
    next unless $on;
    if($x=~/^\|/){ my @c=cells($x); next if $x=~/^\|[\s:|-]+$/;
      if(!@hd){@hd=@c;next}
      my %c; $c{$hd[$_]//"col$_"}=$c[$_]//'' for 0..$#c;
      my $p=$c[0]; my $case; my $reply=''; my $src='';
      if(exists $c{Strength}||exists $c{Evidence}){ my($ek)=grep{/^Evidence/}@hd; $case=$ek?$c{$ek}:$c[1]; ($reply)=map{$c{$_}}grep{/^Best reply/}@hd; $src=$c{Source}//''}
      else { my @o=grep{$_ && !/^(Source|Strength|Weight)$/}@hd[1..$#hd]; $case=join '; ',map{"$_: ".($c{$_}//'')}@o; $src=$c{Source}//''}
      if(($reply//"")=~/^(As (above|for|before|in)|The same|Same)\b/ && @it && $it[-1]{reply}){ $reply.=" [The reply to \"$it[-1]{p}\", the item before it in the book file, reads: $it[-1]{reply}]" }
      push @it,{p=>$p,case=>$case,reply=>$reply//'',src=>$src,sec=>$sec,r=>[refs($p,$n)]};
    } else { @hd=() if $x=~/^\s*$/;
      if($sec=~/^Neutral/ && $x=~/^- (.*)/){ my $b=$1; while($k+1<@l && $l[$k+1]=~/^\s+\S/){$k++; my $y=$l[$k]; $y=~s/^\s+//; $b.=" $y"}
        my $p=$b=~/^(.*?\*\*.*?\*\*)/?$1:substr($b,0,60); my $q=$p; $q=~s/\*//g;
        my @r=refs($q,$n); @r=refs(substr($b,0,120),$n) unless @r;
        push @it,{p=>$q,case=>$b,reply=>'',src=>'',sec=>$sec,r=>\@r}; } }
  }
  my @v=grep{grep{($_>>16)==$n}@{$_->{r}}}@it; my %isv=map{$_=>1}@v; my @o=grep{!$isv{$_}}@it;
  my $first=sub{(sort{$a<=>$b}grep{($_>>16)==$n}@{$_[0]{r}})[0]};
  @v=sort{$first->($a)<=>$first->($b)}@v;
  my($slug)=$f=~m{/([^/]+)\.md$}; open my $w,'>',"$out/$slug.md" or die;
  print $w "# $names[$i]: evidence to review\n\nGenerated by `scripts/nt-evidence.pl`; see [the introduction](README.md) first. ".(scalar @it)." items, in\npassage order, without ratings. The Greek is a Textus Receptus and the Syriac is\nthe printed SEDRA text in Hebrew letters.\n\n";
  my $k=0; my $em=sub{ my($g)=@_; $k++; my $id=sprintf '%s-%03d',$code[$i],$k; $g->{id}=$id; print $w "### $id: $g->{p}\n\n"; my @r=@{$g->{r}}; my $more=@r>6?@r-6:0; @r=@r[0..5] if $more;
     for my $r(@r){ my $s=join ' ',map{fin($_)}@{$sy{$r}||[]}; print $w "- **".name($r)."**\n  - Greek: ".join(' ',@{$gr{$r}})."\n  - Syriac: ".($s||'(none)')."\n  - English of the Syriac: ".($en{$r}//'(none)')."\n"}
     print $w "- (and $more more verses)\n" if $more; print $w "\n" if @r;
     print $w "**Observation or claim:** $g->{case}\n\n"; print $w "**Reply:** $g->{reply}\n\n" if $g->{reply}; print $w "**Source:** $g->{src}\n\n" if $g->{src}; print $w "**Your view:**\n\n";
     my @f=($id,$names[$i],$g->{p},$g->{case},$g->{reply},$g->{src}); s/[\t\r\n]+/ /g for @f; push @tsv,join("\t",@f,'','','',''); };
  print $w "## Passages\n\n"; $em->($_) for @v; if(@o){print $w "## Not tied to one passage of this book\n\n"; $em->($_) for @o}
  close $w; $total+=@it; $count{$i}=[$slug,scalar @it,scalar @v]; }
open my $o,'>',"$out/all-evidence.tsv" or die; print $o join("\t",'id','book','passage','observation or claim','reply','source','explained by Greek > Syriac?','explained by Aramaic source > Syriac?','explained by Aramaic source, later revised to Greek?','my weight'),"\n"; print $o "$_\n" for @tsv; close $o;
# complete list: names
my(%lx,%lv,%gl,%gv);
for(q_('data/sedra.db','select l.keyLexeme,l.strLexeme,w.strWord,o.book,o.chapter,o.verse from occurrences o join words w using(keyWord) join lexemes l using(keyLexeme) where l.keyAttrCategory in (6,12)')){my($k,$lx,$w,$b,$c,$v)=@$_; next if $b<40; $lx{$k}=$lx; $lv{$k}{($b<<16)|($c<<8)|$v}{$w}++}
for(q_('data/haqor.db','select g.ref,l.lemma from greek_word g join greek_lemma l using(lemma_id)')){my($r,$l)=@$_; next unless $l=~/^\p{Lu}/; $gv{$l}{$r}=1}
my %at; for my $l(keys %gv){push @{$at{$_}},$l for keys %{$gv{$l}}}
open my $m,'>',"$out/all-names.tsv" or die; print $m "Syriac name\tforms in the text\tverses\tfirst verse\tclosest Greek name\tverses shared\tverses of the Greek name\n";
for my $k(sort{(sort{$a<=>$b}keys %{$lv{$a}})[0]<=>(sort{$a<=>$b}keys %{$lv{$b}})[0]||$a<=>$b}keys %lv){ my @r=sort{$a<=>$b}keys %{$lv{$k}}; my %h; for my $r(@r){$h{$_}++ for @{$at{$r}||[]}} my($best)=sort{2*$h{$b}/(@r+keys %{$gv{$b}})<=>2*$h{$a}/(@r+keys %{$gv{$a}})||$a cmp $b}keys %h; my %f; $f{$_}++ for map{keys %$_}values %{$lv{$k}};
  print $m join("\t",fin($lx{$k}),join(' ',map{fin($_)}sort keys %f),scalar @r,name($r[0]),$best//'',$best?$h{$best}:0,$best?scalar keys %{$gv{$best}}:0),"\n"}
close $m;
# complete list: verses where the Greek marks a word as translated or as Hebrew
open my $e,'>',"$out/all-explained-words.md" or die; print $e "# Every verse where the Greek says a word is translated or is Hebrew\n\nGenerated by `scripts/nt-evidence.pl` from the Greek words for \"translate\" and\n\"in Hebrew\". Nothing was picked by hand. Explanations worded only as \"that is\" or\n\"called\" are not caught.\n\n";
my $ne=0; for my $r(sort{$a<=>$b}keys %gr){ my $g=join ' ',@{$gr{$r}}; next unless $g=~/ρμηνευ|ρμηνεύ|ρμήνευ|βραϊστ|βραΐδ|βραϊκ/i; $ne++; print $e "- **".name($r)."**\n  - Greek: $g\n  - Syriac: ".join(' ',map{fin($_)}@{$sy{$r}||[]})."\n  - English of the Syriac: ".($en{$r}//'')."\n"} close $e;
print STDERR "$total items, ".(scalar keys %lv)." names, $ne explained-word verses\n"; print join("\t",$_,@{$count{$_}}),"\n" for sort{$a<=>$b}keys %count;
