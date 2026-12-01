
# ProposedCaseDraft


## Properties

Name | Type
------------ | -------------
`description` | string
`precondition` | string
`priority` | string
`steps` | [Array&lt;CreateStep&gt;](CreateStep.md)
`tags` | Array&lt;string&gt;
`title` | string

## Example

```typescript
import type { ProposedCaseDraft } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "description": null,
  "precondition": null,
  "priority": null,
  "steps": null,
  "tags": null,
  "title": null,
} satisfies ProposedCaseDraft

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ProposedCaseDraft
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


