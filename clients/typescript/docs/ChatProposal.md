
# ChatProposal


## Properties

Name | Type
------------ | -------------
`cases` | [Array&lt;ProposedCaseDraft&gt;](ProposedCaseDraft.md)
`links` | [Array&lt;ProposedLinkDraft&gt;](ProposedLinkDraft.md)
`placement` | [ChatPlacement](ChatPlacement.md)
`requirements` | [Array&lt;ProposedRequirementDraft&gt;](ProposedRequirementDraft.md)

## Example

```typescript
import type { ChatProposal } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "cases": null,
  "links": null,
  "placement": null,
  "requirements": null,
} satisfies ChatProposal

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ChatProposal
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


