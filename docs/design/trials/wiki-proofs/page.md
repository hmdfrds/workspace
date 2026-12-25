A lost card is refused.[^lost] A pass lasts twelve hours.

[^lost]: A lost card is refused
    1. stops it: [SignIn.java](../Map/library-backend/src/SignIn.java "if (card.isLost()) {")
    2. says it to the person: [login.component.html](../Map/library-ui/src/login.component.html "This card was reported lost")
    3. tests it: [SignInTest.java](../Map/library-backend/test/SignInTest.java "void aLostCardIsRefused()")
