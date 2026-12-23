# Compare each transcribed page with the scan's own text layer, which is independent of it.
# A word counts as confirmed if its letters occur in the layer's run of letters on that page;
# the control looks for the same words on the next page. Then: between two confirmed
# neighbours, where the layer has a different known word, does ours side with the Peshitta?
use strict; use utf8; use open qw(:std :encoding(UTF-8)); my ($P,$PDF,$T)=@ARGV; # usage, from the repository root: check-layer.pl POPPLER_BIN SOURCE.PDF PAGEDIR
 my(%o,%w);
sub c{my$s=$_[0];$s=~tr/אבגדהוזחטיכךלמםנןסעפףצץקרשת/ܐܒܓܕܗܘܙܚܛܝܟܟܠܡܡܢܢܣܥܦܦܨܨܩܪܫܬ/;$s=~s/[^\x{710}-\x{72C}]//g;$s}
for my $f (sort glob "$T/*.1"){my($p)=$f=~/(\d+)\.1$/;open my $i,'<',$f;while(<$i>){push@{$w{$p}},map{c($_)}split' ',(split/\t/)[2] if/^V\t/}next unless$w{$p};local$/;open my$q,'-|:encoding(UTF-8)',"$P/pdftotext",'-f',$p,'-l',$p,'-raw',$PDF,'-';$o{$p}=c(scalar<$q>)}
my %pw;open my$q,'-|:encoding(UTF-8)','sqlite3','-readonly','data/haqor.db','select word from syriac_word';while(<$q>){$pw{c($_)}=1}
my@p=sort keys%w;my($n,$k,$z)=(0,0,0);my@diff;for my$j(0..$#p){my$p=$p[$j];my@w=@{$w{$p}};my($a,$b)=(0,0);my$x=$p[($j+1)%@p];for my$m(0..$#w){my$w=$w[$m];next if length$w<4;$a++;my$h=index($o{$p},$w)>=0;$b+=$h;$z++ if index($o{$x},$w)>=0;
 if(!$h&&$m&&$m<$#w&&$o{$p}=~/\Q$w[$m-1]\E(.{2,12}?)\Q$w[$m+1]\E/&&length($w[$m-1])>2&&length($w[$m+1])>2){push@diff,"$p ours $w layer $1".($pw{$1}||($1=~m{^[ܘܕܒܠ](.+)}&&$pw{$1})?' KNOWN':'')}}$n+=$a;$k+=$b;printf"low %s %d %.0f%%\n",$p,$a,100*$b/$a if$b/$a<.5}
printf"%d pages, %d words of 4+ letters: %.1f%% confirmed, control %.1f%%\n",scalar@p,$n,100*$k/$n,100*$z/$n;my@k=grep/KNOWN/,@diff;printf"single-word differences %d, layer a known word %d\n",scalar@diff,scalar@k;print"$_\n"for@k;
