import re
# widths: middle = window - menu - tree - chat; from the picture now.png (2000 px = 1440 pt)
k=1440/2000
print('page text from',606*k,'to',1495*k,'=',(1495-606)*k)
for n in (2,3,4,5,6): print(n,'parties: between two columns',round(640/n),'pt ~ letters at 13 pt',int(640/n/6.6))
