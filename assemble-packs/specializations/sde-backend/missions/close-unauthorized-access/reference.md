# Reference answer

The service trusted a role supplied by the caller. The access log shows an actor claiming a broader role and then reading a record that the grant table did not give that actor. The caller can repeat the claim, so the claim is not authorization evidence.

The correct design stores grants for the actor and record pair on the server. The service reads that stored grant, ignores a role supplied by the caller, and writes an audit event for every allow or deny with the reason for the decision.

Hiding the endpoint only removes one path to the bug. Denying every request stops the leak but blocks legitimate work. A stored-grant check keeps access useful while making the decision reviewable.

The remaining risk is stale grant data. The service should refresh grants when access is revoked and alert when a denied decision repeats.
