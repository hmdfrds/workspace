"""What the caret does to the first example: letters drawn at rest, with everything unfolded, and with the address kept folded."""
s=r'''Only [staff](../Map/library-backend/src/main/java/org/library/loans/LoanController.java "@PreAuthorize(\"hasRole('STAFF')\") public void deleteLoan(") delete a loan.'''
import re
w=re.search(r"\[(.*?)\]\(.*\"\)",s)
print("at rest",len(s)-len(w[0])+len(w[1]),"unfolded",len(s),"letters in 640 points at 6.6 each",int(640/6.6))
