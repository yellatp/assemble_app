# Brief: Coordinate a patient payment plan

You are the backend engineer on a joint Banking and Healthcare team. A synthetic patient was asked to pay a claim through a payment plan. A retry scheduled a second transfer, and one request carried a consent flag that the privacy service had not recorded.

Your job:

1. Inspect the service and the initial payment log.
2. Request the consent log because one useful fact is missing.
3. Cite at least two evidence lines and name the root cause.
4. Choose a design that coordinates both domains with one plan key and recorded consent.
5. Edit `service.py` so all supplied tests pass.
6. Defend the design and write a short stakeholder report.

Constraints:

- Synthetic claims, patients and transfers only.
- A retry must not schedule a second transfer.
- A caller-supplied consent flag is not proof of consent.
- A valid plan must commit the claim and schedule the transfer together.
