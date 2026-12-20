# Score a merge.pl word list against a corrected text.
#   score.pl TEXT MERGED FIRST_VERSE LAST_VERSE
# TEXT has the corrected words, space separated; MERGED is merge.pl output
# for one chapter. Prints right and wrong per confidence class.
use strict; use warnings; use utf8; use open qw(:std :utf8);
my($gtf,$mf,$lo,$hi)=@ARGV; my @g; { open my $h,'<:utf8',$gtf or die; while(<$h>){ push @g,split } }
my @m; { open my $h,'<:utf8',$mf or die; while(<$h>){ chomp; my @f=split /\t/; my($c,$v)=split /:/,$f[0]; next unless $v>=$lo && $v<=$hi; push @m,\@f } }
my($n,$k)=(scalar @g,scalar @m); my(@S,@T); $S[0][0]=0; $S[$_][0]=-$_,$T[$_][0]=1 for 1..$n; $S[0][$_]=-$_,$T[0][$_]=2 for 1..$k;
for my $i(1..$n){ for my $j(1..$k){ my $d=$S[$i-1][$j-1]+($g[$i-1] eq $m[$j-1][1]?2:-1); my $u=$S[$i-1][$j]-1; my $l=$S[$i][$j-1]-1;
 if($d>=$u&&$d>=$l){$S[$i][$j]=$d;$T[$i][$j]=0}elsif($u>=$l){$S[$i][$j]=$u;$T[$i][$j]=1}else{$S[$i][$j]=$l;$T[$i][$j]=2} } }
my($i,$j)=($n,$k); my(%ok,%bad); my $miss=0; my @rep;
while($i>0||$j>0){ my $t=$T[$i][$j]; if($t==0){ my $c=$m[$j-1][2]; if($g[$i-1] eq $m[$j-1][1]){$ok{$c}++}else{$bad{$c}++; unshift @rep,"WRONG[$c] page=$g[$i-1] ocr=$m[$j-1][1] ($m[$j-1][0])"} $i--;$j-- }
 elsif($t==1){ $miss++; unshift @rep,"MISSING page=$g[$i-1]"; $i-- } else { my $c=$m[$j-1][2]; $bad{$c}++; unshift @rep,"EXTRA[$c] ocr=$m[$j-1][1] ($m[$j-1][0])"; $j-- } }
print "page words=$n merged tokens=$k missing=$miss\n"; for my $c(qw(A B C)){ printf "class %s: right=%d wrong=%d\n",$c,$ok{$c}//0,$bad{$c}//0 } print "$_\n" for @rep;
