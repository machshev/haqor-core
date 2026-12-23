# Compare burkitt.tsv with the corrected Matthew 27: check-matthew27.pl sinaitic.tsv burkitt.tsv REPO
use strict;use utf8;use open qw(:std :encoding(UTF-8));my(%g,%o);my%p;
sub ld{my($f,$h)=@_;open my$i,'<',$f or die$f;while(<$i>){next if/^#/;chomp;my($r,$t)=split/\t/;next unless$r=~/^MAT 27:/;$t=~s/\?//g;push@{$h->{$r}},split' ',$t}}
ld($ARGV[0],\%g);ld($ARGV[1],\%o);my$M='';my$q=`sqlite3 -readonly -separator '|' $ARGV[2]/data/haqor.db "select ref&255,word from nt_word join syriac_word using(word_id) where ref>>8=40*256+27 order by ref,ord"`;utf8::decode($q);$q=~tr/אבגדהוזחטיכךלמםנןסעפףצץקרשת/ܐܒܓܕܗܘܙܚܛܝܟܟܠܡܡܢܢܣܥܦܦܨܨܩܪܫܬ/;for(split/\n/,$q){my($v,$w)=split/\|/;$p{"MAT 27:$v"}{$w}=1}
my($n,$ok,$pe)=(0,0,0);for my$r(sort{($a=~/:(\d+)/)[0]<=>($b=~/:(\d+)/)[0]}keys%g){my%c;$c{$_}++for@{$o{$r}||[]};my@m;for(@{$g{$r}}){$n++;if($c{$_}){$c{$_}--;$ok++}else{push@m,$_}}my@x=grep{$c{$_}>0}keys%c;if(@m||@x){my$t=grep{$p{$r}{$_}}@x;$pe+=$t;print"$r corrected: @m | ours: ",join(' ',map{$p{$r}{$_}?"$_(P)":$_}@x),"\n"}}
printf"%d words, %d the same (%.1f%%); ours differs and equals the Peshitta: %d\n",$n,$ok,100*$ok/$n,$pe;
