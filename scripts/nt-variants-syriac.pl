# Matthew 27: where the Sinaitic Old Syriac and the Peshitta use different words,
# does one Greek word lie behind both? Run from the repository root.
use strict; use warnings; use utf8; use open qw(:std :encoding(UTF-8)); use List::Util qw(shuffle max min); srand(7);
sub q_ {my($d,$s)=@_;open my $f,'-|:encoding(UTF-8)','sqlite3','-readonly','-separator',"\t",$d,$s or die; map{chomp;[split /\t/,$_,-1]}<$f>}
my(%t,%lex,%w2l);for(q_('data/haqor.db',"select g.lexeme_id,g.lemma,g.links,l.lexeme from syriac_greek g join syriac_lexeme l using(lexeme_id)")){$t{$_->[0]}{$_->[1]}=$_->[2]}
for(q_('data/sedra.db',"select w.strWord,w.keyLexeme,l.strLexeme,count(o.keyWord) from words w join lexemes l using(keyLexeme) left join occurrences o using(keyWord) group by w.keyWord")){$w2l{$_->[0]}{$_->[1]}+=$_->[3]+.01;$lex{$_->[1]}=$_->[2]}
sub lx {my $w=shift;for my $p('','ו','ד','ל','ב','וד','דל','דב','ול','וב','ודל','ודב'){next unless $w=~/^$p(.{2,})$/||$p eq'';my $r=$p eq''?$w:substr($w,length$p);if($w2l{$r}){my($l)=sort{$w2l{$r}{$b}<=>$w2l{$r}{$a}||$a<=>$b}keys %{$w2l{$r}};return $l}}undef}
my(%p,%g);push @{$p{$_->[0]}},[$_->[1],$_->[2]] for q_('data/sedra.db',"select chapter||':'||verse,w.strWord,w.keyLexeme from occurrences o join words w using(keyWord) where book=40 and chapter=27 order by o.rowid");
push @{$g{$_->[0]}},$_->[1] for q_('data/haqor.db',"select ((ref>>8)&255)||':'||(ref&255),lemma from greek_word join greek_lemma using(lemma_id) where (ref>>8)=".((40<<8)|27)." order by position");
my %h;@h{split //,'ܐܒܓܕܗܘܙܚܛܝܟܠܡܢܣܥܦܨܩܪܫܬ'}=split //,'אבגדהוזחטיכלמנסעפצקרשת';
open my $f,'<','src_texts/OldSyriac/sinaitic.tsv';my @s;my($n,$same,$none)=(0,0,0);while(<$f>){next if /^#/;chomp;my($r,$x)=split /\t/;my($cv)=$r=~/(\d+:\d+)/;$x=~s/(.)/$h{$1}\/\/$1/ge;my @o=map{[$_,lx($_)]}split / +/,$x;my @a=@{$p{$cv}||[]};my @d;$d[$_][0]=-$_ for 0..@a;$d[0][$_]=-$_ for 0..@o;my $eq=sub{my($a,$b)=@_;$a->[0]eq$b->[0]||(defined $b->[1]&&$a->[1]==$b->[1])};
 for my $i(1..@a){for my $j(1..@o){$d[$i][$j]=max($d[$i-1][$j-1]+($eq->($a[$i-1],$o[$j-1])?2:-1),$d[$i-1][$j]-1,$d[$i][$j-1]-1)}}my($i,$j)=(scalar@a,scalar@o);$n+=@o;
 while($i||$j){if($i&&$j){my $e=$eq->($a[$i-1],$o[$j-1]);if($d[$i][$j]==$d[$i-1][$j-1]+($e?2:-1)){if($e){$same++}else{my($A,$B)=($a[$i-1],$o[$j-1]);if(!defined $B->[1]){$none++;push @s,[$cv,$A,$B]}else{push @s,[$cv,$A,$B]}}$i--;$j--;next}}if($i&&$d[$i][$j]==$d[$i-1][$j]-1){$i--}else{$j--}}}
print "Old Syriac words $n, same word as Peshitta $same, different word in the same place ".@s."\n";
my @T=grep{defined $_->[2][1]&&$t{$_->[1][1]}&&$t{$_->[2][1]}}@s;my $hit=0;my $here=0;my @B=map{$_->[2][1]}@T;my($c,$N)=(0,0);
sub cov {my($a,$b)=@_;grep{$t{$b}{$_}}keys %{$t{$a}||{}}}
for(1..200){my @q=shuffle@B;for my $i(0..$#T){next if $q[$i]==$T[$i][1][1];$N++;$c++ if cov($T[$i][1][1],$q[$i])}}
for(@T){my @c=cov($_->[1][1],$_->[2][1]);my %v=map{$_=>1}@{$g{$_->[0]}};my @in=grep{$v{$_}}@c;$hit++ if@c;$here++ if@in;}
printf "testable %d; one Greek word renders to both %d (%.0f%%), chance %.1f%%; that Greek word stands in the TR verse %d (%.0f%%)\n",scalar@T,$hit,100*$hit/@T,100*$c/$N,$here,100*$here/@T;
for(sort{(split /:/,$a->[0])[1]<=>(split /:/,$b->[0])[1]}@s){my @c=(defined $_->[2][1])?cov($_->[1][1],$_->[2][1]):();print "27 $_->[0] Pesh $_->[1][0] | Sin $_->[2][0] | ".(defined $_->[2][1]?'':'(unknown form) ').join(', ',@c)."\n"}
