
# ChatConfirmResponse


## Properties

Name | Type
------------ | -------------
`cases` | [Array&lt;TestCaseDetail&gt;](TestCaseDetail.md)
`created_folder_id` | string
`events` | [Array&lt;ChatCreationEventPublic&gt;](ChatCreationEventPublic.md)
`links_created` | number
`requirements` | [Array&lt;Requirement&gt;](Requirement.md)

## Example

```typescript
import type { ChatConfirmResponse } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "cases": null,
  "created_folder_id": null,
  "events": null,
  "links_created": null,
  "requirements": null,
} satisfies ChatConfirmResponse

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ChatConfirmResponse
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


